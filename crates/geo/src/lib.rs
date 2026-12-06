//! Offline place lookup from the GeoNames `cities15000` dump.
//!
//! 34,267 places, alternate names (including Thai), latitude, longitude,
//! country, population, and IANA timezone. Coordinates without a city use
//! `tzf-rs`. No network and no model.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::io::{BufRead, BufReader};
use std::sync::OnceLock;

use flate2::read::GzDecoder;
use serde::Serialize;
use tzf_rs::DefaultFinder;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

const DATA: &[u8] = include_bytes!("../data/cities15000.txt.gz");

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Place {
    pub name: String,
    pub country: String,
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: String,
}

impl Place {
    pub fn label(&self) -> String {
        if self.country.is_empty() {
            self.name.clone()
        } else {
            format!("{}, {}", self.name, self.country)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeoError {
    Empty,
    NotFound(String),
    Ambiguous(Vec<String>),
}

impl fmt::Display for GeoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GeoError::Empty => write!(f, "place name is empty"),
            GeoError::NotFound(name) => write!(f, "unknown place '{name}'"),
            GeoError::Ambiguous(candidates) => write!(
                f,
                "place is ambiguous, try one of: {}",
                candidates.join("; ")
            ),
        }
    }
}

impl std::error::Error for GeoError {}

struct City {
    name: String,
    country: String,
    country_code: String,
    latitude: f64,
    longitude: f64,
    timezone: String,
    population: u64,
}

struct Index {
    cities: Vec<City>,
    by_name: HashMap<String, Vec<u32>>,
    thai: Vec<(String, u32)>,
}

static INDEX: OnceLock<Index> = OnceLock::new();
static FINDER: OnceLock<DefaultFinder> = OnceLock::new();

fn index() -> &'static Index {
    INDEX.get_or_init(|| {
        let decoder = GzDecoder::new(DATA);
        let reader = BufReader::new(decoder);
        let mut cities = Vec::with_capacity(34_000);
        let mut by_name: HashMap<String, Vec<u32>> = HashMap::with_capacity(300_000);

        for line in reader.lines() {
            let line = line.expect("bundled GeoNames data is valid utf-8");
            let fields: Vec<&str> = line.split('\t').collect();
            if fields.len() < 18 {
                continue;
            }
            let latitude: f64 = fields[4].parse().unwrap_or(0.0);
            let longitude: f64 = fields[5].parse().unwrap_or(0.0);
            let country_code = fields[8].to_string();
            let country = rust_iso3166::from_alpha2(&country_code)
                .map(|country| country.name.to_string())
                .unwrap_or_else(|| country_code.clone());
            let population: u64 = fields[14].parse().unwrap_or(0);
            let timestamp = fields[17];
            let timezone = if timestamp.contains('/') {
                timestamp.to_string()
            } else {
                String::new()
            };
            let city_id = cities.len() as u32;
            cities.push(City {
                name: fields[1].to_string(),
                country,
                country_code,
                latitude,
                longitude,
                timezone,
                population,
            });

            push_name(&mut by_name, city_id, fields[1]);
            push_name(&mut by_name, city_id, fields[2]);
            for alternate in fields[3].split(',') {
                if alternate
                    .chars()
                    .all(|character| character.is_ascii() || is_thai(character))
                {
                    push_name(&mut by_name, city_id, alternate);
                }
            }
        }

        for ids in by_name.values_mut() {
            ids.sort_unstable();
            ids.dedup();
        }
        let mut thai = Vec::new();
        for (key, ids) in &by_name {
            if key.chars().any(is_thai) {
                for id in ids {
                    thai.push((key.clone(), *id));
                }
            }
        }
        thai.sort_by(|left, right| {
            right
                .0
                .chars()
                .count()
                .cmp(&left.0.chars().count())
                .then_with(|| left.0.cmp(&right.0))
        });
        thai.dedup();

        Index {
            cities,
            by_name,
            thai,
        }
    })
}

fn push_name(names: &mut HashMap<String, Vec<u32>>, city: u32, raw: &str) {
    let key = normalize(raw);
    if key.chars().count() >= 2 {
        names.entry(key).or_default().push(city);
    }
}

fn finder() -> &'static DefaultFinder {
    FINDER.get_or_init(DefaultFinder::new)
}

fn is_thai(character: char) -> bool {
    ('\u{0E00}'..='\u{0E7F}').contains(&character)
}

pub fn normalize(input: &str) -> String {
    input
        .nfd()
        .filter(|character| !is_combining_mark(*character))
        .collect::<String>()
        .to_lowercase()
        .replace(['_', '.'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn resolve(query: &str) -> Result<Place, GeoError> {
    let query = query.trim();
    if query.is_empty() {
        return Err(GeoError::Empty);
    }
    let (name_part, country_part) = match query.split_once(',') {
        Some((name, country)) => (name.trim(), Some(country.trim())),
        None => (query, None),
    };
    let key = normalize(name_part);
    if key.is_empty() {
        return Err(GeoError::Empty);
    }
    let country = country_part.map(normalize);
    let idx = index();

    let mut ids = exact_ids(idx, &key);
    ids = filter_country(idx, ids, country.as_deref());
    match ids.len() {
        1 => return Ok(place(idx, ids[0])),
        n if n > 1 => return Err(ambiguous(idx, ids)),
        _ => {}
    }

    if key.chars().count() < 3 {
        return Err(GeoError::NotFound(query.to_string()));
    }
    let mut ids = prefix_ids(idx, &key);
    ids = filter_country(idx, ids, country.as_deref());
    match ids.len() {
        1 => Ok(place(idx, ids[0])),
        0 => Err(GeoError::NotFound(query.to_string())),
        _ => Err(ambiguous(idx, ids)),
    }
}

fn exact_ids(idx: &Index, key: &str) -> Vec<u32> {
    idx.by_name.get(key).cloned().unwrap_or_default()
}

fn prefix_ids(idx: &Index, key: &str) -> Vec<u32> {
    let mut ids = Vec::new();
    for (name, cities) in &idx.by_name {
        if name.starts_with(key) {
            ids.extend_from_slice(cities);
            if ids.len() > 4_000 {
                break;
            }
        }
    }
    ids.sort_unstable();
    ids.dedup();
    ids
}

fn filter_country(idx: &Index, ids: Vec<u32>, country: Option<&str>) -> Vec<u32> {
    let Some(country) = country else {
        return ids;
    };
    let alias_code = match country {
        "united states" | "usa" | "us" => Some("us"),
        "uk" | "united kingdom" | "great britain" => Some("gb"),
        "south korea" => Some("kr"),
        "north korea" => Some("kp"),
        "russia" => Some("ru"),
        "vietnam" => Some("vn"),
        "laos" => Some("la"),
        "czech republic" => Some("cz"),
        "ivory coast" => Some("ci"),
        "bolivia" => Some("bo"),
        "venezuela" => Some("ve"),
        "iran" => Some("ir"),
        "syria" => Some("sy"),
        "taiwan" => Some("tw"),
        _ => None,
    };
    ids.into_iter()
        .filter(|id| {
            let city = &idx.cities[*id as usize];
            normalize(&city.country) == country
                || city.country_code.to_lowercase() == country
                || alias_code.is_some_and(|code| city.country_code.eq_ignore_ascii_case(code))
        })
        .collect()
}

fn ambiguous(idx: &Index, mut ids: Vec<u32>) -> GeoError {
    ids.sort_unstable_by(|left, right| {
        idx.cities[*right as usize]
            .population
            .cmp(&idx.cities[*left as usize].population)
            .then_with(|| {
                idx.cities[*left as usize]
                    .name
                    .cmp(&idx.cities[*right as usize].name)
            })
    });
    let mut labels: Vec<String> = Vec::new();
    for id in ids {
        let label = place(idx, id).label();
        if !labels.contains(&label) {
            labels.push(label);
        }
        if labels.len() >= 8 {
            break;
        }
    }
    GeoError::Ambiguous(labels)
}

fn place(idx: &Index, id: u32) -> Place {
    let city = &idx.cities[id as usize];
    Place {
        name: city.name.clone(),
        country: city.country.clone(),
        latitude: city.latitude,
        longitude: city.longitude,
        timezone: if city.timezone.is_empty() {
            timezone_at(city.latitude, city.longitude)
        } else {
            city.timezone.clone()
        },
    }
}

pub fn timezone_at(latitude: f64, longitude: f64) -> String {
    let name = finder().get_tz_name(longitude, latitude);
    if name.is_empty() {
        "UTC".to_string()
    } else {
        name.to_string()
    }
}

/// Build a place from explicit coordinates. Useful when a birth certificate
/// gives lat/lon but no city name.
pub fn at_coordinates(latitude: f64, longitude: f64) -> Place {
    Place {
        name: format!("{latitude:.4}, {longitude:.4}"),
        country: String::new(),
        latitude,
        longitude,
        timezone: timezone_at(latitude, longitude),
    }
}

/// Find the first known place in free text. Thai alternate names are scanned
/// directly; English looks after common prepositions.
pub fn find_in_text(text: &str) -> Option<Place> {
    let normalized = normalize(text);
    let idx = index();

    for (name, city) in &idx.thai {
        if normalized.contains(name) {
            return Some(place(idx, *city));
        }
    }

    for marker in ["born in ", "from ", "in ", "at "] {
        if let Some(position) = normalized.find(marker) {
            let rest = &normalized[position + marker.len()..];
            let rest = rest
                .split(|character: char| {
                    character.is_ascii_digit() || matches!(character, ',' | ';' | '(' | ')')
                })
                .next()
                .unwrap_or(rest)
                .trim();
            if rest.len() >= 3 {
                for end in (3..=rest.len()).rev() {
                    if !rest.is_char_boundary(end) {
                        continue;
                    }
                    if let Ok(place) = resolve(&rest[..end]) {
                        return Some(place);
                    }
                }
            }
        }
    }
    None
}

/// Build the index eagerly. Hosts can call this in a background thread so the
/// first user request does not pay the parse cost.
pub fn warm() {
    let _ = index();
}

pub fn city_count() -> usize {
    index().cities.len()
}

pub fn country_codes() -> BTreeMap<String, String> {
    // Kept for callers that need a small code-to-name lookup without another
    // dependency on the raw GeoNames file.
    let mut output = BTreeMap::new();
    for city in &index().cities {
        output
            .entry(city.country_code.clone())
            .or_insert_with(|| city.country.clone());
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_bangkok_with_timezone() {
        let place = resolve("Bangkok").unwrap();
        assert_eq!(place.country, "Thailand");
        assert_eq!(place.timezone, "Asia/Bangkok");
        assert!((place.latitude - 13.75).abs() < 0.5);
        assert!((place.longitude - 100.5).abs() < 0.5);
    }

    #[test]
    fn resolves_thai_alternate_names() {
        let place = resolve("กรุงเทพ").unwrap();
        assert_eq!(place.name, "Bangkok");
        let place = resolve("เชียงใหม่").unwrap();
        assert_eq!(place.name, "Chiang Mai");
        let place = resolve("ยะลา").unwrap();
        assert_eq!(place.name, "Yala");
    }

    #[test]
    fn resolves_city_and_country() {
        let place = resolve("Bangkok, Thailand").unwrap();
        assert_eq!(place.country, "Thailand");
        assert!(matches!(
            resolve("Springfield"),
            Err(GeoError::Ambiguous(_))
        ));
    }

    #[test]
    fn unknown_place_is_typed() {
        assert!(matches!(
            resolve("Nowhereville123"),
            Err(GeoError::NotFound(_))
        ));
    }

    #[test]
    fn finds_place_inside_thai_sentence() {
        let place = find_in_text("ดูดวงที่เชียงใหม่ 1992-08-08 16:49").unwrap();
        assert_eq!(place.name, "Chiang Mai");
        let place = find_in_text("born in Bangkok on 1992-08-08").unwrap();
        assert_eq!(place.name, "Bangkok");
    }

    #[test]
    fn timezone_lookup_covers_major_cities() {
        assert_eq!(timezone_at(40.7143, -74.0060), "America/New_York");
        assert_eq!(timezone_at(35.6762, 139.6503), "Asia/Tokyo");
        assert_eq!(timezone_at(13.7563, 100.5018), "Asia/Bangkok");
    }

    #[test]
    fn index_has_the_geonames_dataset() {
        assert!(city_count() > 34_000);
    }
}
