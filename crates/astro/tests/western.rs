use chrono::{NaiveDate, NaiveTime};
use now_astro::{BirthData, ChartRequest, Track, compute};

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
fn reference_birth_yields_leo_sun_and_twelve_placidus_houses() {
    let chart = compute(&ChartRequest::new(reference(), Track::Western)).unwrap();
    assert_eq!(chart.houses.len(), 12);
    assert_eq!(chart.positions.len(), 12);
    let sun = chart.position("Sun").expect("sun position");
    assert!(
        (sun.longitude - 136.2).abs() < 0.6,
        "sun longitude was {}",
        sun.longitude
    );
    assert_eq!(sun.sign, "Leo");
    assert!((0.0..360.0).contains(&chart.angles.ascendant));
    assert_eq!(chart.engine, "astro-calc-core/analytic");
}
