//! Offline place lookup. 10,596 cities from the `cities` crate, IANA timezone
//! from `tzf-rs`. No network, no model.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;

use cities::all;
use serde::Serialize;
use tzf_rs::DefaultFinder;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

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
        format!("{}, {}", self.name, self.country)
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

struct Index {
    by_name: BTreeMap<String, Vec<usize>>,
    aliases: &'static [(&'static str, &'static str)],
}

static INDEX: OnceLock<Index> = OnceLock::new();
static FINDER: OnceLock<DefaultFinder> = OnceLock::new();

const ALIASES: &[(&str, &str)] = &[
    ("กรุงเทพ", "Bangkok"),
    ("กรุงเทพมหานคร", "Bangkok"),
    ("เชียงใหม่", "Chiang Mai"),
    ("เชียงราย", "Chiang Rai"),
    ("ภูเก็ต", "Phuket"),
    ("พัทยา", "Pattaya"),
    ("ขอนแก่น", "Khon Kaen"),
    ("หาดใหญ่", "Hat Yai"),
    ("นครราชสีมา", "Nakhon Ratchasima"),
    ("โคราช", "Nakhon Ratchasima"),
    ("อุดรธานี", "Udon Thani"),
    ("สุราษฎร์ธานี", "Surat Thani"),
    ("ยะลา", "Yala"),
    ("สงขลา", "Songkhla"),
    ("นครศรีธรรมราช", "Nakhon Si Thammarat"),
    ("อุบลราชธานี", "Ubon Ratchathani"),
    ("ลำปาง", "Lampang"),
    ("น่าน", "Nan"),
    ("แม่ฮ่องสอน", "Mae Hong Son"),
    ("พิษณุโลก", "Phitsanulok"),
    ("อยุธยา", "Ayutthaya"),
    ("พระนครศรีอยุธยา", "Ayutthaya"),
    ("สมุทรปราการ", "Samut Prakan"),
    ("นนทบุรี", "Nonthaburi"),
    ("ปทุมธานี", "Pathum Thani"),
    ("ชลบุรี", "Chon Buri"),
    ("ระยอง", "Rayong"),
    ("จันทบุรี", "Chanthaburi"),
    ("ตราด", "Trat"),
    ("กาญจนบุรี", "Kanchanaburi"),
    ("ราชบุรี", "Ratchaburi"),
    ("เพชรบุรี", "Phetchaburi"),
    ("หัวหิน", "Hua Hin"),
    ("ประจวบคีรีขันธ์", "Prachuap Khiri Khan"),
    ("ชุมพร", "Chumphon"),
    ("ระนอง", "Ranong"),
    ("พังงา", "Phang Nga"),
    ("กระบี่", "Krabi"),
    ("ตรัง", "Trang"),
    ("พัทลุง", "Phatthalung"),
    ("ปัตตานี", "Pattani"),
    ("นราธิวาส", "Narathiwat"),
    ("สตูล", "Satun"),
];

fn index() -> &'static Index {
    INDEX.get_or_init(|| {
        let mut by_name: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (id, city) in all().iter().enumerate() {
            by_name.entry(normalize(city.city)).or_default().push(id);
        }
        Index {
            by_name,
            aliases: ALIASES,
        }
    })
}

fn finder() -> &'static DefaultFinder {
    FINDER.get_or_init(DefaultFinder::new)
}

pub fn normalize(input: &str) -> String {
    input
        .nfd()
        .filter(|character| !is_combining_mark(*character))
        .collect::<String>()
        .to_lowercase()
        .replace('_', " ")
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

    let alias = index()
        .aliases
        .iter()
        .find(|(alias, _)| normalize(alias) == normalize(name_part))
        .map(|(_, target)| *target);
    let name_part = alias.unwrap_or(name_part);
    let key = normalize(name_part);
    let country = country_part
        .map(normalize)
        .or_else(|| alias.map(|_| normalize("Thailand")));

    let matches = index().by_name.get(&key).cloned().unwrap_or_default();
    let filtered = filter_country(&matches, country.as_deref());

    match filtered.len() {
        1 => return Ok(place(filtered[0])),
        n if n > 1 => {
            return Err(GeoError::Ambiguous(
                filtered.iter().take(8).map(|id| label(*id)).collect(),
            ));
        }
        _ => {}
    }

    if key.len() < 3 {
        return Err(GeoError::NotFound(query.to_string()));
    }
    let mut prefix = Vec::new();
    for (candidate, ids) in &index().by_name {
        if candidate.starts_with(&key) && candidate != &key {
            prefix.extend(ids.iter().copied());
        }
    }
    let filtered = filter_country(&prefix, country.as_deref());
    let mut labels: Vec<String> = filtered.iter().map(|id| label(*id)).collect();
    labels.sort();
    labels.dedup();
    match labels.len() {
        1 => Ok(place(filtered[0])),
        0 => Err(GeoError::NotFound(query.to_string())),
        _ => Err(GeoError::Ambiguous(labels.into_iter().take(8).collect())),
    }
}

fn filter_country(ids: &[usize], country: Option<&str>) -> Vec<usize> {
    let Some(country) = country else {
        return ids.to_vec();
    };
    ids.iter()
        .copied()
        .filter(|id| normalize(all()[*id].country) == country)
        .collect()
}

fn label(id: usize) -> String {
    let city = &all()[id];
    format!("{}, {}", city.city, city.country)
}

fn place(id: usize) -> Place {
    let city = &all()[id];
    Place {
        name: city.city.to_string(),
        country: city.country.to_string(),
        latitude: city.latitude,
        longitude: city.longitude,
        timezone: timezone_at(city.latitude, city.longitude),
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

/// Find the first known place in free text. Thai aliases are matched directly;
/// English looks after common prepositions such as `in` and `from`.
pub fn find_in_text(text: &str) -> Option<Place> {
    let normalized = normalize(text);

    let mut aliases: Vec<&(&str, &str)> = index().aliases.iter().collect();
    aliases.sort_by_key(|(alias, _)| std::cmp::Reverse(alias.chars().count()));
    for (alias, target) in aliases {
        if normalized.contains(&normalize(alias)) {
            return resolve(target).ok();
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

pub fn city_count() -> usize {
    all().len()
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
    fn resolves_thai_aliases() {
        let place = resolve("กรุงเทพ").unwrap();
        assert_eq!(place.name, "Bangkok");
        let place = resolve("เชียงใหม่").unwrap();
        assert_eq!(place.name, "Chiang Mai");
        let place = resolve("ยะลา").unwrap();
        assert_eq!(place.name, "Yala");
    }

    #[test]
    fn resolves_city_and_country() {
        let place = resolve("Portland, United States").unwrap();
        assert_eq!(place.country, "United States");
        assert!(matches!(resolve("Yala"), Err(GeoError::Ambiguous(_))));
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
    fn index_has_the_full_dataset() {
        assert!(city_count() > 10_000);
    }
}
