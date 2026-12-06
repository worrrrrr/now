use astro_calc_core::{Body, CoordSystem, Ephemeris, GeoPos, JdUt, Perspective};
use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveTime, TimeZone, Utc};
use serde::Serialize;

use crate::aspects::{Aspect, between};
use crate::compute;
use crate::error::AstroError;
use crate::types::{BirthData, BodyPosition, Chart, ChartRequest, Track, norm360, signed_delta};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SynastryAspect {
    pub a: String,
    pub b: String,
    pub kind: String,
    pub orb: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Synastry {
    pub first: Chart,
    pub second: Chart,
    pub aspects: Vec<SynastryAspect>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TransitReport {
    pub julian_day_ut: f64,
    pub positions: Vec<BodyPosition>,
    pub to_natal: Vec<SynastryAspect>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CompositeChart {
    pub positions: Vec<BodyPosition>,
    pub aspects: Vec<Aspect>,
}

fn western(birth: &BirthData) -> Result<Chart, AstroError> {
    compute(&ChartRequest::new(birth.clone(), Track::Western))
}

fn utc_birth(birth: &BirthData, at: DateTime<Utc>) -> BirthData {
    BirthData {
        date: at.date_naive(),
        time: at.time(),
        timezone: "UTC".into(),
        latitude: birth.latitude,
        longitude: birth.longitude,
        altitude_m: birth.altitude_m,
    }
}

fn cross_aspects(first: &Chart, second: &Chart) -> Vec<SynastryAspect> {
    let mut out = Vec::new();
    for a in &first.positions {
        for b in &second.positions {
            if let Some(aspect) = between(&a.body, &b.body, a.longitude, b.longitude) {
                out.push(SynastryAspect {
                    a: a.body.clone(),
                    b: b.body.clone(),
                    kind: format!("{:?}", aspect.kind).to_ascii_lowercase(),
                    orb: aspect.orb,
                });
            }
        }
    }
    out.sort_by(|a, b| a.orb.total_cmp(&b.orb));
    out
}

pub fn synastry(first: &BirthData, second: &BirthData) -> Result<Synastry, AstroError> {
    let first_chart = western(first)?;
    let second_chart = western(second)?;
    let aspects = cross_aspects(&first_chart, &second_chart);
    Ok(Synastry {
        first: first_chart,
        second: second_chart,
        aspects,
    })
}

pub fn progressed(birth: &BirthData, age_years: f64) -> Result<Chart, AstroError> {
    let resolved = crate::time::resolve_time(birth)?;
    let progressed_at = resolved.utc + Duration::seconds((age_years * 86_400.0) as i64);
    western(&utc_birth(birth, progressed_at))
}

pub fn solar_return(birth: &BirthData, year: i32) -> Result<Chart, AstroError> {
    let natal = western(birth)?;
    let target = natal
        .position("Sun")
        .map(|position| position.longitude)
        .ok_or_else(|| AstroError::Ephemeris("natal Sun missing".into()))?;
    let date = NaiveDate::from_ymd_opt(year, birth.date.month(), birth.date.day())
        .or_else(|| NaiveDate::from_ymd_opt(year, 3, 1))
        .ok_or_else(|| AstroError::Ephemeris("invalid return date".into()))?;
    let start = Utc
        .from_utc_datetime(&date.and_time(NaiveTime::from_hms_opt(12, 0, 0).unwrap()))
        .timestamp() as f64
        / 86_400.0
        + 2_440_587.5;
    let eph = Ephemeris::analytic();
    let geo = GeoPos::new(birth.latitude, birth.longitude, birth.altitude_m)
        .map_err(|e| AstroError::InvalidCoordinates(e.to_string()))?;
    let mut jd = start;
    for _ in 0..12 {
        let sun = eph
            .calc_position(
                Body::Sun,
                JdUt(jd),
                geo,
                CoordSystem::Ecliptic,
                Perspective::Geocentric,
            )
            .map_err(|e| AstroError::Ephemeris(e.to_string()))?;
        let delta = signed_delta(target, sun.lng);
        jd += delta / 0.985_647;
        if delta.abs() < 1e-7 {
            break;
        }
    }
    let at = JdUt(jd)
        .to_utc()
        .map_err(|e| AstroError::Ephemeris(e.to_string()))?;
    western(&utc_birth(birth, at))
}

pub fn transits(birth: &BirthData, at: DateTime<Utc>) -> Result<TransitReport, AstroError> {
    let natal = western(birth)?;
    let transit = western(&utc_birth(birth, at))?;
    Ok(TransitReport {
        julian_day_ut: transit.julian_day_ut,
        positions: transit.positions.clone(),
        to_natal: cross_aspects(&transit, &natal),
    })
}

pub fn composite(first: &BirthData, second: &BirthData) -> Result<CompositeChart, AstroError> {
    let first = western(first)?;
    let second = western(second)?;
    let mut positions = Vec::new();
    for a in &first.positions {
        if let Some(b) = second.position(&a.body) {
            let delta = signed_delta(a.longitude, b.longitude);
            let longitude = norm360(a.longitude + delta / 2.0);
            positions.push(BodyPosition {
                body: a.body.clone(),
                longitude,
                latitude: 0.0,
                speed: 0.0,
                retrograde: false,
                sign: crate::types::sign_name(longitude).to_string(),
                degree_in_sign: crate::types::degree_in_sign(longitude),
                house: a.house,
                nakshatra: None,
            });
        }
    }
    let aspects = crate::western::all_aspects(&positions);
    Ok(CompositeChart { positions, aspects })
}
