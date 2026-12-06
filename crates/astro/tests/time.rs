use chrono::{NaiveDate, NaiveTime};
use now_astro::{AstroError, BirthData, resolve_time};

fn reference() -> BirthData {
    BirthData {
        date: NaiveDate::from_ymd_opt(1992, 8, 8).unwrap(),
        time: NaiveTime::from_hms_opt(16, 49, 0).unwrap(),
        timezone: "Asia/Bangkok".into(),
        latitude: 16.05,
        longitude: 101.28,
        altitude_m: 0.0,
    }
}

#[test]
fn bangkok_local_birth_time_converts_to_the_expected_ut_julian_day() {
    let resolved = resolve_time(&reference()).unwrap();
    assert_eq!(resolved.offset_seconds, 7 * 3600);
    let expected = astro_calc_core::JdUt::from_iso("1992-08-08T09:49:00")
        .unwrap()
        .value();
    assert!((resolved.julian_day - expected).abs() < 1e-9);
}

#[test]
fn unknown_timezone_returns_a_typed_error_with_suggestions() {
    let mut birth = reference();
    birth.timezone = "Asia/Bangko".into();
    let err = resolve_time(&birth).unwrap_err();
    assert!(matches!(err, AstroError::UnknownTimezone { .. }));
    assert!(err.to_string().to_lowercase().contains("bangkok"));
}
