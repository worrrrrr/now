use chrono::{Datelike, Duration, NaiveDateTime, Timelike};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use astro_calc_core::{Body, CoordSystem, Ephemeris, GeoPos, JdUt, Perspective};

use crate::error::AstroError;
use crate::types::BirthData;

pub const STEMS: [&str; 10] = ["甲", "乙", "丙", "丁", "戊", "己", "庚", "辛", "壬", "癸"];
pub const BRANCHES: [&str; 12] = [
    "子", "丑", "寅", "卯", "辰", "巳", "午", "未", "申", "酉", "戌", "亥",
];

const HIDDEN_STEMS: [&[&str]; 12] = [
    &["癸"],
    &["己", "癸", "辛"],
    &["甲", "丙", "戊"],
    &["乙"],
    &["戊", "乙", "癸"],
    &["丙", "庚", "戊"],
    &["丁", "己"],
    &["己", "丁", "乙"],
    &["庚", "壬", "戊"],
    &["辛"],
    &["戊", "辛", "丁"],
    &["壬", "甲"],
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LuckPillar {
    pub pillar: String,
    pub start_age: f64,
    pub end_age: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BranchInteraction {
    pub kind: String,
    pub branches: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BaziChart {
    pub year_pillar: String,
    pub month_pillar: String,
    pub day_pillar: String,
    pub hour_pillar: String,
    pub day_master: String,
    pub solar_longitude: f64,
    pub elements: BTreeMap<String, u8>,
    pub hidden_stems: BTreeMap<String, Vec<String>>,
    pub ten_gods: BTreeMap<String, String>,
    pub luck_pillars: Vec<LuckPillar>,
    pub interactions: Vec<BranchInteraction>,
    pub useful_god: String,
}

pub fn compute_bazi(birth: &BirthData) -> Result<BaziChart, AstroError> {
    compute_bazi_with_gender(birth, "male")
}

pub fn compute_bazi_with_gender(birth: &BirthData, gender: &str) -> Result<BaziChart, AstroError> {
    compute_bazi_with_options(birth, gender, false)
}

pub fn compute_bazi_with_options(
    birth: &BirthData,
    gender: &str,
    true_solar: bool,
) -> Result<BaziChart, AstroError> {
    let resolved = crate::time::resolve_time(birth)?;
    let geo = GeoPos::new(birth.latitude, birth.longitude, birth.altitude_m)
        .map_err(|e| AstroError::InvalidCoordinates(e.to_string()))?;
    let eph = Ephemeris::analytic();
    let sun = eph
        .calc_position(
            Body::Sun,
            JdUt::from_utc(&resolved.utc),
            geo,
            CoordSystem::Ecliptic,
            Perspective::Geocentric,
        )
        .map_err(|e| AstroError::Ephemeris(e.to_string()))?;
    Ok(compute_from_with_options(
        birth,
        sun.lng,
        gender,
        true_solar,
        resolved.offset_seconds,
    ))
}

pub fn compute_from(birth: &BirthData, solar_longitude: f64) -> BaziChart {
    compute_from_with_gender(birth, solar_longitude, "male")
}

pub fn compute_from_with_gender(
    birth: &BirthData,
    solar_longitude: f64,
    gender: &str,
) -> BaziChart {
    compute_from_with_options(birth, solar_longitude, gender, false, 0)
}

pub fn compute_from_with_options(
    birth: &BirthData,
    solar_longitude: f64,
    gender: &str,
    true_solar: bool,
    offset_seconds: i32,
) -> BaziChart {
    let (adjusted_date, adjusted_time) = if true_solar {
        let minutes = solar_time_offset(birth, offset_seconds);
        let adjusted =
            NaiveDateTime::new(birth.date, birth.time) + Duration::seconds((minutes * 60.0) as i64);
        (adjusted.date(), adjusted.time())
    } else {
        (birth.date, birth.time)
    };
    let month_index = ((solar_longitude - 315.0).rem_euclid(360.0) / 30.0).floor() as i32;
    let mut year = birth.date.year();
    if birth.date.month() <= 2 && solar_longitude < 315.0 {
        year -= 1;
    }
    let year_stem = (year - 4).rem_euclid(10) as usize;
    let year_branch = (year - 4).rem_euclid(12) as usize;
    let month_branch = (2 + month_index).rem_euclid(12) as usize;
    let first_month_stem = ((year_stem as i32 % 5) * 2 + 2).rem_euclid(10) as usize;
    let month_stem = (first_month_stem + month_index as usize) % 10;

    let jdn = adjusted_date.num_days_from_ce() as i64 + 1_721_425;
    let day_index = (jdn + 49).rem_euclid(60) as usize;
    let day_stem = day_index % 10;
    let day_branch = day_index % 12;
    let hour_branch = (adjusted_time.hour() as usize).div_ceil(2) % 12;
    let hour_stem = ((day_stem % 5) * 2 + hour_branch) % 10;

    let pillars = [
        pillar(year_stem, year_branch),
        pillar(month_stem, month_branch),
        pillar(day_stem, day_branch),
        pillar(hour_stem, hour_branch),
    ];

    let mut elements: BTreeMap<String, u8> = BTreeMap::new();
    for (stem, branch) in [
        (year_stem, year_branch),
        (month_stem, month_branch),
        (day_stem, day_branch),
        (hour_stem, hour_branch),
    ] {
        *elements.entry(stem_element(stem).to_string()).or_insert(0) += 1;
        *elements
            .entry(branch_element(branch).to_string())
            .or_insert(0) += 1;
    }

    let mut hidden_stems = BTreeMap::new();
    let mut ten_gods = BTreeMap::new();
    for (label, stem, branch) in [
        ("year", year_stem, year_branch),
        ("month", month_stem, month_branch),
        ("day", day_stem, day_branch),
        ("hour", hour_stem, hour_branch),
    ] {
        let hidden = HIDDEN_STEMS[branch]
            .iter()
            .map(|stem| stem.to_string())
            .collect::<Vec<_>>();
        for (hidden_index, hidden_stem) in hidden.iter().enumerate() {
            if let Some(stem_index) = STEMS.iter().position(|candidate| candidate == hidden_stem) {
                ten_gods.insert(
                    format!("{label}.hidden{hidden_index}"),
                    ten_god(day_stem, stem_index).to_string(),
                );
            }
        }
        if label != "day" {
            ten_gods.insert(label.to_string(), ten_god(day_stem, stem).to_string());
        }
        hidden_stems.insert(label.to_string(), hidden);
    }

    let yang_year = year_stem.is_multiple_of(2);
    let male = !matches!(
        gender.to_ascii_lowercase().as_str(),
        "female" | "f" | "woman"
    );
    let forward = (yang_year && male) || (!yang_year && !male);
    let month_progress = (solar_longitude - 315.0).rem_euclid(360.0) % 30.0;
    let days = if forward {
        30.0 - month_progress
    } else {
        month_progress
    } / 0.985_647;
    let start_age = days / 3.0;
    let mut luck_pillars = Vec::new();
    let month_cycle = sexagenary(month_stem, month_branch);
    for step in 1..=8 {
        let offset = if forward { step } else { -step };
        let cycle = (month_cycle as i32 + offset).rem_euclid(60) as usize;
        let age = start_age + (step as f64 - 1.0) * 10.0;
        luck_pillars.push(LuckPillar {
            pillar: pillar(cycle % 10, cycle % 12),
            start_age: age,
            end_age: age + 10.0,
        });
    }

    let interactions = detect_interactions(&pillars);
    let useful_god = suggest_useful_god(day_stem, &hidden_stems);

    BaziChart {
        year_pillar: pillars[0].clone(),
        month_pillar: pillars[1].clone(),
        day_pillar: pillars[2].clone(),
        hour_pillar: pillars[3].clone(),
        day_master: pillar(day_stem, day_branch),
        solar_longitude,
        elements,
        hidden_stems,
        ten_gods,
        interactions,
        useful_god,
        luck_pillars,
    }
}

pub fn annual_pillar(year: i32) -> String {
    pillar(
        (year - 4).rem_euclid(10) as usize,
        (year - 4).rem_euclid(12) as usize,
    )
}

fn solar_time_offset(birth: &BirthData, offset_seconds: i32) -> f64 {
    let standard_meridian = (offset_seconds as f64 / 3600.0) * 15.0;
    let longitude_minutes = 4.0 * (birth.longitude - standard_meridian);
    let day = birth.date.ordinal() as f64;
    let b = 2.0 * std::f64::consts::PI * (day - 81.0) / 364.0;
    let equation = 9.87 * (2.0 * b).sin() - 7.53 * b.cos() - 1.5 * b.sin();
    longitude_minutes + equation
}

fn detect_interactions(pillars: &[String; 4]) -> Vec<BranchInteraction> {
    let indices: Vec<usize> = pillars
        .iter()
        .filter_map(|pillar| {
            let branch = pillar.chars().nth(1)?;
            BRANCHES
                .iter()
                .position(|candidate| candidate.starts_with(branch))
        })
        .collect();
    let mut out = Vec::new();
    let clashes = [(0usize, 6usize), (1, 7), (2, 8), (3, 9), (4, 10), (5, 11)];
    for (a, b) in clashes {
        if indices.contains(&a) && indices.contains(&b) {
            out.push(BranchInteraction {
                kind: "clash".into(),
                branches: format!("{}{}", BRANCHES[a], BRANCHES[b]),
                description: "Branch clash".into(),
            });
        }
    }
    let harmonies = [(0usize, 1usize), (2, 11), (3, 10), (4, 9), (5, 8), (6, 7)];
    for (a, b) in harmonies {
        if indices.contains(&a) && indices.contains(&b) {
            out.push(BranchInteraction {
                kind: "harmony".into(),
                branches: format!("{}{}", BRANCHES[a], BRANCHES[b]),
                description: "Six harmony".into(),
            });
        }
    }
    let trines = [(8usize, 0usize, 4usize), (11, 3, 7), (2, 6, 10), (5, 9, 1)];
    for (a, b, c) in trines {
        if indices.contains(&a) && indices.contains(&b) && indices.contains(&c) {
            out.push(BranchInteraction {
                kind: "trine".into(),
                branches: format!("{}{}{}", BRANCHES[a], BRANCHES[b], BRANCHES[c]),
                description: "Three harmony".into(),
            });
        }
    }
    out
}

fn suggest_useful_god(day_stem: usize, hidden_stems: &BTreeMap<String, Vec<String>>) -> String {
    let day_element = day_stem / 2;
    let mut counts = [0u8; 5];
    for (position, stems) in hidden_stems {
        let _ = position;
        for stem in stems {
            if let Some(index) = STEMS.iter().position(|candidate| candidate == stem) {
                counts[index / 2] += 1;
            }
        }
    }
    let resource = (day_element + 4) % 5;
    let support = counts[day_element] + counts[resource];
    let total: u8 = counts.iter().sum();
    if support * 2 >= total {
        format!(
            "{} + {} (support the day master)",
            element_name(day_element),
            element_name(resource)
        )
    } else {
        let output = (day_element + 1) % 5;
        let wealth = (day_element + 2) % 5;
        format!(
            "{} + {} (drain and balance)",
            element_name(output),
            element_name(wealth)
        )
    }
}

fn element_name(index: usize) -> &'static str {
    match index % 5 {
        0 => "Wood",
        1 => "Fire",
        2 => "Earth",
        3 => "Metal",
        _ => "Water",
    }
}

fn pillar(stem: usize, branch: usize) -> String {
    format!("{}{}", STEMS[stem % 10], BRANCHES[branch % 12])
}

fn sexagenary(stem: usize, branch: usize) -> usize {
    (0..60)
        .find(|index| index % 10 == stem % 10 && index % 12 == branch % 12)
        .unwrap_or(0)
}

fn stem_element(stem: usize) -> &'static str {
    match stem % 10 / 2 {
        0 => "Wood",
        1 => "Fire",
        2 => "Earth",
        3 => "Metal",
        _ => "Water",
    }
}

fn branch_element(branch: usize) -> &'static str {
    match branch % 12 {
        0 | 11 => "Water",
        2 | 3 => "Wood",
        5 | 6 => "Fire",
        8 | 9 => "Metal",
        _ => "Earth",
    }
}

fn ten_god(day_stem: usize, other_stem: usize) -> &'static str {
    let day_element = day_stem / 2;
    let other_element = other_stem / 2;
    let same_polarity = day_stem % 2 == other_stem % 2;
    if day_element == other_element {
        return if same_polarity {
            "Friend (比肩)"
        } else {
            "Rob Wealth (劫财)"
        };
    }
    if (day_element + 1) % 5 == other_element {
        return if same_polarity {
            "Eating God (食神)"
        } else {
            "Hurting Officer (伤官)"
        };
    }
    if (day_element + 2) % 5 == other_element {
        return if same_polarity {
            "Indirect Wealth (偏财)"
        } else {
            "Direct Wealth (正财)"
        };
    }
    if (other_element + 2) % 5 == day_element {
        return if same_polarity {
            "Seven Killings (七杀)"
        } else {
            "Direct Officer (正官)"
        };
    }
    if same_polarity {
        "Indirect Resource (偏印)"
    } else {
        "Direct Resource (正印)"
    }
}
