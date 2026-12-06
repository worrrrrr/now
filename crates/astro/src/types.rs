use chrono::{NaiveDate, NaiveTime};
use serde::{Deserialize, Serialize};

pub const SIGNS: [&str; 12] = [
    "Aries",
    "Taurus",
    "Gemini",
    "Cancer",
    "Leo",
    "Virgo",
    "Libra",
    "Scorpio",
    "Sagittarius",
    "Capricorn",
    "Aquarius",
    "Pisces",
];

pub fn norm360(deg: f64) -> f64 {
    deg.rem_euclid(360.0)
}

/// Signed difference a - b in (-180, 180].
pub fn signed_delta(a: f64, b: f64) -> f64 {
    let mut d = (a - b).rem_euclid(360.0);
    if d > 180.0 {
        d -= 360.0;
    }
    d
}

pub fn sign_index(longitude: f64) -> usize {
    (norm360(longitude) / 30.0).floor() as usize % 12
}

pub fn sign_name(longitude: f64) -> &'static str {
    SIGNS[sign_index(longitude)]
}

pub fn degree_in_sign(longitude: f64) -> f64 {
    norm360(longitude) % 30.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Track {
    Western,
    Vedic,
    Bazi,
    HumanDesign,
}

impl Track {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Western => "western",
            Self::Vedic => "vedic",
            Self::Bazi => "bazi",
            Self::HumanDesign => "human_design",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "western" | "west" => Some(Self::Western),
            "vedic" | "jyotish" => Some(Self::Vedic),
            "bazi" | "bazi_" | "four_pillars" => Some(Self::Bazi),
            "human_design" | "humandesign" | "hd" => Some(Self::HumanDesign),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BirthData {
    pub date: NaiveDate,
    pub time: NaiveTime,
    pub timezone: String,
    pub latitude: f64,
    pub longitude: f64,
    pub altitude_m: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChartOptions {
    pub house_system: String,
    pub ayanamsha: String,
    pub include_stars: bool,
    pub gender: String,
    pub true_solar: bool,
}

impl Default for ChartOptions {
    fn default() -> Self {
        Self {
            house_system: "placidus".into(),
            ayanamsha: "lahiri".into(),
            include_stars: false,
            gender: "male".into(),
            true_solar: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChartRequest {
    pub birth: BirthData,
    pub track: Track,
    pub options: ChartOptions,
}

impl ChartRequest {
    pub fn new(birth: BirthData, track: Track) -> Self {
        let mut options = ChartOptions::default();
        if track == Track::Vedic {
            options.house_system = "whole_sign".into();
        }
        Self {
            birth,
            track,
            options,
        }
    }

    pub fn with_options(mut self, options: ChartOptions) -> Self {
        self.options = options;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NakshatraInfo {
    pub name: String,
    pub number: u8,
    pub pada: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BodyPosition {
    pub body: String,
    pub longitude: f64,
    pub latitude: f64,
    pub speed: f64,
    pub retrograde: bool,
    pub sign: String,
    pub degree_in_sign: f64,
    pub house: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nakshatra: Option<NakshatraInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cusp {
    pub house: u8,
    pub longitude: f64,
    pub sign: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Angles {
    pub ascendant: f64,
    pub midheaven: f64,
    pub descendant: f64,
    pub imum_coeli: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartMeta {
    pub timezone: String,
    pub offset_seconds: i32,
    pub utc: String,
    pub house_system: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ayanamsha: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Chart {
    pub track: String,
    pub engine: String,
    pub julian_day_ut: f64,
    pub positions: Vec<BodyPosition>,
    pub houses: Vec<Cusp>,
    pub angles: Angles,
    pub aspects: Vec<crate::aspects::Aspect>,
    pub meta: ChartMeta,
    pub details: serde_json::Value,
}

impl Chart {
    pub fn position(&self, body: &str) -> Option<&BodyPosition> {
        self.positions
            .iter()
            .find(|p| p.body.eq_ignore_ascii_case(body))
    }
}
