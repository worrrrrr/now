use astro_calc_core::{
    Ayanamsha, Ephemeris, GeoPos, HouseSystem, JdUt, angles as compute_angles,
    houses as compute_houses,
};

use crate::error::AstroError;
use crate::types::{Angles, Chart, ChartMeta, ChartRequest, Track};
use crate::vedic;
use crate::western;

pub const ENGINE: &str = "astro-calc-core/analytic";

pub struct ChartEngine {
    eph: Ephemeris,
}

impl Default for ChartEngine {
    fn default() -> Self {
        Self::analytic()
    }
}

impl ChartEngine {
    pub fn analytic() -> Self {
        Self {
            eph: Ephemeris::analytic(),
        }
    }

    pub fn compute(&self, request: &ChartRequest) -> Result<Chart, AstroError> {
        let resolved = crate::time::resolve_time(&request.birth)?;
        let geo = GeoPos::new(
            request.birth.latitude,
            request.birth.longitude,
            request.birth.altitude_m,
        )
        .map_err(|e| AstroError::InvalidCoordinates(e.to_string()))?;
        let jd = JdUt::from_utc(&resolved.utc);
        let house_system = parse_house_system(&request.options.house_system);
        let houses = compute_houses(jd, geo, house_system);
        let angles = compute_angles(jd, geo);
        let mut positions = western::positions(&self.eph, jd, geo, |lng| houses.house_of(lng))?;
        let mut aspects = western::all_aspects(&positions);
        let mut ayanamsha = None;

        let details = match request.track {
            Track::Western => serde_json::to_value(western::details(
                &self.eph,
                jd,
                geo,
                &positions,
                &aspects,
                request.options.include_stars,
            )?)
            .unwrap_or(serde_json::Value::Null),
            Track::Vedic => {
                let ayanamsha_kind = parse_ayanamsha(&request.options.ayanamsha);
                let value = self
                    .eph
                    .ayanamsha(jd, ayanamsha_kind)
                    .map_err(|e| AstroError::Ephemeris(e.to_string()))?;
                ayanamsha = Some(value);
                vedic::apply_sidereal(&mut positions, value);
                aspects = western::all_aspects(&positions);
                serde_json::to_value(vedic::details(
                    &self.eph,
                    jd,
                    &request.birth,
                    &positions,
                    &request.options.ayanamsha,
                )?)
                .unwrap_or(serde_json::Value::Null)
            }
            Track::Bazi => serde_json::to_value(crate::bazi::compute_bazi_with_options(
                &request.birth,
                &request.options.gender,
                request.options.true_solar,
            )?)
            .unwrap_or(serde_json::Value::Null),
            Track::HumanDesign => {
                serde_json::to_value(crate::human_design::compute_human_design(&request.birth)?)
                    .unwrap_or(serde_json::Value::Null)
            }
        };

        let houses = western::cusps(&houses.cusps);
        Ok(Chart {
            track: request.track.as_str().to_string(),
            engine: ENGINE.to_string(),
            julian_day_ut: resolved.julian_day,
            positions,
            houses,
            angles: Angles {
                ascendant: angles.ascendant,
                midheaven: angles.mc,
                descendant: (angles.ascendant + 180.0).rem_euclid(360.0),
                imum_coeli: (angles.mc + 180.0).rem_euclid(360.0),
            },
            aspects,
            meta: ChartMeta {
                timezone: resolved.timezone,
                offset_seconds: resolved.offset_seconds,
                utc: resolved.utc.to_rfc3339(),
                house_system: request.options.house_system.clone(),
                ayanamsha,
            },
            details,
        })
    }
}

fn parse_house_system(value: &str) -> HouseSystem {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "whole" | "whole_sign" | "w" => HouseSystem::WholeSign,
        "equal" | "e" => HouseSystem::Equal,
        "vehlow" | "v" => HouseSystem::Vehlow,
        "porphyry" | "o" => HouseSystem::Porphyry,
        "koch" | "k" => HouseSystem::Koch,
        "alcabitius" | "b" => HouseSystem::Alcabitius,
        "campanus" | "c" => HouseSystem::Campanus,
        "regiomontanus" | "r" => HouseSystem::Regiomontanus,
        "topocentric" | "t" => HouseSystem::Topocentric,
        "morinus" | "m" => HouseSystem::Morinus,
        "meridian" | "x" => HouseSystem::Meridian,
        "horizontal" | "h" => HouseSystem::Horizontal,
        "krusinski" | "u" => HouseSystem::Krusinski,
        _ => HouseSystem::Placidus,
    }
}

fn parse_ayanamsha(value: &str) -> Ayanamsha {
    match value
        .trim()
        .to_ascii_lowercase()
        .replace(['-', ' '], "_")
        .as_str()
    {
        "tropical" => Ayanamsha::Tropical,
        "krishnamurti" | "kp" => Ayanamsha::Krishnamurti,
        "raman" => Ayanamsha::Raman,
        "yukteshwar" => Ayanamsha::Yukteshwar,
        "true_citra" | "chitra" => Ayanamsha::TrueCitra,
        "true_revati" | "revati" => Ayanamsha::TrueRevati,
        "true_pushya" | "pushya" => Ayanamsha::TruePushya,
        "true_mula" | "mula" => Ayanamsha::TrueMula,
        _ => Ayanamsha::Lahiri,
    }
}

pub fn compute(request: &ChartRequest) -> Result<Chart, AstroError> {
    ChartEngine::analytic().compute(request)
}
