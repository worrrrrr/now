use chrono::{DateTime, NaiveDateTime, Offset, TimeZone, Utc};
use chrono_tz::Tz;

use crate::error::AstroError;
use crate::types::BirthData;

#[derive(Debug, Clone)]
pub struct ResolvedTime {
    pub utc: DateTime<Utc>,
    pub julian_day: f64,
    pub offset_seconds: i32,
    pub timezone: String,
}

/// Convert a local birth time in an IANA zone to UTC and a Julian Day in UT.
pub fn resolve_time(birth: &BirthData) -> Result<ResolvedTime, AstroError> {
    let tz = parse_timezone(&birth.timezone)?;
    let naive = NaiveDateTime::new(birth.date, birth.time);
    let local = tz
        .from_local_datetime(&naive)
        .single()
        .ok_or_else(|| AstroError::AmbiguousTime(birth.timezone.clone()))?;
    let utc = local.with_timezone(&Utc);
    let julian_day = astro_calc_core::JdUt::from_utc(&utc).value();
    Ok(ResolvedTime {
        utc,
        julian_day,
        offset_seconds: local.offset().fix().local_minus_utc(),
        timezone: tz.name().to_string(),
    })
}

fn parse_timezone(input: &str) -> Result<Tz, AstroError> {
    if let Ok(tz) = input.parse::<Tz>() {
        return Ok(tz);
    }
    let needle = input
        .rsplit('/')
        .next()
        .unwrap_or(input)
        .to_ascii_lowercase();
    let mut suggestions: Vec<String> = chrono_tz::TZ_VARIANTS
        .iter()
        .filter(|tz| tz.name().to_ascii_lowercase().contains(&needle))
        .map(|tz| tz.name().to_string())
        .collect();
    if suggestions.is_empty() && needle.len() >= 3 {
        let short = &needle[..3];
        suggestions = chrono_tz::TZ_VARIANTS
            .iter()
            .filter(|tz| tz.name().to_ascii_lowercase().contains(short))
            .take(3)
            .map(|tz| tz.name().to_string())
            .collect();
    }
    suggestions.sort();
    suggestions.dedup();
    suggestions.truncate(3);
    Err(AstroError::UnknownTimezone {
        input: input.to_string(),
        suggestions,
    })
}
