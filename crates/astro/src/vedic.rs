use std::collections::BTreeMap;

use astro_calc_core::{Ephemeris, JdUt, Karana, NakshatraScheme, Tithi, Yoga, to_sidereal};
use chrono::{DateTime, Datelike, Utc};
use serde::Serialize;

use crate::types::{
    BirthData, BodyPosition, ChartRequest, NakshatraInfo, SIGNS, Track, degree_in_sign, norm360,
    sign_index, sign_name,
};
use crate::{AstroError, compute};

const YOGA_NAMES: [&str; 27] = [
    "Vishkambha",
    "Priti",
    "Ayushman",
    "Saubhagya",
    "Shobhana",
    "Atiganda",
    "Sukarma",
    "Dhriti",
    "Shula",
    "Ganda",
    "Vriddhi",
    "Dhruva",
    "Vyaghata",
    "Harshana",
    "Vajra",
    "Siddhi",
    "Vyatipata",
    "Variyana",
    "Parigha",
    "Shiva",
    "Siddha",
    "Sadhya",
    "Shubha",
    "Shukla",
    "Brahma",
    "Indra",
    "Vaidhriti",
];

const DASHA_LORDS: [&str; 9] = [
    "Ketu", "Venus", "Sun", "Moon", "Mars", "Rahu", "Jupiter", "Saturn", "Mercury",
];
const DASHA_YEARS: [f64; 9] = [7.0, 20.0, 6.0, 10.0, 7.0, 18.0, 16.0, 19.0, 17.0];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Panchanga {
    pub tithi: String,
    pub tithi_number: u8,
    pub paksha: String,
    pub karana: String,
    pub yoga: String,
    pub vara: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DashaPeriod {
    pub lord: String,
    pub years: f64,
    pub starts: String,
    pub ends: String,
    pub subperiods: Vec<DashaPeriod>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VedicDetails {
    pub ayanamsha: String,
    pub panchanga: Panchanga,
    pub moon_nakshatra: String,
    pub vimshottari: Vec<DashaPeriod>,
    pub navamsa: BTreeMap<String, String>,
}

/// Convert tropical positions in place to the sidereal zodiac of the given ayanamsha.
pub fn apply_sidereal(positions: &mut [BodyPosition], ayanamsha: f64) {
    let scheme = NakshatraScheme::Equal;
    for position in positions.iter_mut() {
        let sidereal = norm360(to_sidereal(position.longitude, ayanamsha));
        position.longitude = sidereal;
        position.sign = sign_name(sidereal).to_string();
        position.degree_in_sign = degree_in_sign(sidereal);
        let nakshatra = scheme.at(sidereal);
        position.nakshatra = Some(NakshatraInfo {
            name: format!("{:?}", nakshatra.nakshatra),
            number: nakshatra.num,
            pada: nakshatra.pada,
        });
    }
}

pub fn details(
    _eph: &Ephemeris,
    jd: JdUt,
    birth: &BirthData,
    positions: &[BodyPosition],
    ayanamsha_name: &str,
) -> Result<VedicDetails, crate::AstroError> {
    let sun = positions
        .iter()
        .find(|p| p.body == "Sun")
        .map(|p| p.longitude)
        .unwrap_or(0.0);
    let moon = positions
        .iter()
        .find(|p| p.body == "Moon")
        .map(|p| p.longitude)
        .unwrap_or(0.0);
    let elongation = norm360(moon - sun);
    let tithi = Tithi::from_elongation(elongation);
    let karana = Karana::from_elongation(elongation);
    let yoga = Yoga::from_sum(norm360(sun + moon));
    let paksha = match tithi.paksha() {
        astro_calc_core::Paksha::Shukla => "Shukla",
        astro_calc_core::Paksha::Krishna => "Krishna",
    };
    let vara = match birth.date.weekday() {
        chrono::Weekday::Mon => "Somavara",
        chrono::Weekday::Tue => "Mangalavara",
        chrono::Weekday::Wed => "Budhavara",
        chrono::Weekday::Thu => "Guruvara",
        chrono::Weekday::Fri => "Shukravara",
        chrono::Weekday::Sat => "Shanivara",
        chrono::Weekday::Sun => "Ravivara",
    };

    let moon_nakshatra = positions
        .iter()
        .find(|p| p.body == "Moon")
        .and_then(|p| p.nakshatra.as_ref())
        .map(|n| n.name.clone())
        .unwrap_or_default();

    let nakshatra_span = 360.0 / 27.0;
    let index = ((moon / nakshatra_span).floor() as usize).min(26);
    let traversed = (moon % nakshatra_span) / nakshatra_span;
    let mut vimshottari = Vec::new();
    let start_lord = index % 9;
    let mut start_jd = jd.value() - traversed * DASHA_YEARS[start_lord] * 365.2425;
    for step in 0..9 {
        let lord_index = (start_lord + step) % 9;
        let years = DASHA_YEARS[lord_index];
        vimshottari.push(dasha_period(start_jd, lord_index, years, 0));
        start_jd += years * 365.2425;
    }

    let mut navamsa = BTreeMap::new();
    for position in positions {
        let index = sign_index(position.longitude);
        let part = (position.degree_in_sign / (30.0 / 9.0)).floor() as usize;
        navamsa.insert(
            position.body.clone(),
            SIGNS[(index * 9 + part) % 12].to_string(),
        );
    }

    Ok(VedicDetails {
        ayanamsha: ayanamsha_name.to_string(),
        panchanga: Panchanga {
            tithi: tithi.name().to_string(),
            tithi_number: tithi.num(),
            paksha: paksha.to_string(),
            karana: karana.name().name().to_string(),
            yoga: YOGA_NAMES[(yoga.num() - 1) as usize].to_string(),
            vara: vara.to_string(),
        },
        moon_nakshatra,
        vimshottari,
        navamsa,
    })
}

fn dasha_period(start_jd: f64, lord_index: usize, years: f64, depth: usize) -> DashaPeriod {
    let end_jd = start_jd + years * 365.2425;
    let subperiods = if depth < 2 {
        let mut output = Vec::new();
        let mut cursor = start_jd;
        for step in 0..9 {
            let sub_lord = (lord_index + step) % 9;
            let sub_years = years * DASHA_YEARS[sub_lord] / 120.0;
            output.push(dasha_period(cursor, sub_lord, sub_years, depth + 1));
            cursor += sub_years * 365.2425;
        }
        output
    } else {
        Vec::new()
    };
    DashaPeriod {
        lord: DASHA_LORDS[lord_index].to_string(),
        years,
        starts: JdUt(start_jd).to_iso().unwrap_or_default(),
        ends: JdUt(end_jd).to_iso().unwrap_or_default(),
        subperiods,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GocharaPosition {
    pub body: String,
    pub longitude: f64,
    pub sign: String,
    pub house_from_moon: u8,
}

/// Transit positions at a fixed UTC instant, expressed as houses from the natal Moon.
pub fn gochara(birth: &BirthData, at: DateTime<Utc>) -> Result<Vec<GocharaPosition>, AstroError> {
    let natal = compute(&ChartRequest::new(birth.clone(), Track::Vedic))?;
    let moon_sign = natal
        .position("Moon")
        .map(|position| sign_index(position.longitude))
        .ok_or_else(|| AstroError::Ephemeris("natal Moon missing".into()))?;
    let transit_birth = BirthData {
        date: at.date_naive(),
        time: at.time(),
        timezone: "UTC".into(),
        latitude: birth.latitude,
        longitude: birth.longitude,
        altitude_m: birth.altitude_m,
    };
    let transit = compute(&ChartRequest::new(transit_birth, Track::Vedic))?;
    Ok(transit
        .positions
        .into_iter()
        .map(|position| {
            let house = ((sign_index(position.longitude) + 12 - moon_sign) % 12) as u8 + 1;
            GocharaPosition {
                body: position.body,
                longitude: position.longitude,
                sign: position.sign,
                house_from_moon: house,
            }
        })
        .collect())
}
