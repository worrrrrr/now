use chrono::{NaiveDate, NaiveTime};
use now_astro::{BirthData, ChartRequest, Track, compute};

#[test]
fn lahiri_sidereal_sun_falls_in_cancer_and_ashlesha() {
    let birth = BirthData {
        date: NaiveDate::from_ymd_opt(1992, 8, 8).unwrap(),
        time: NaiveTime::from_hms_opt(16, 49, 0).unwrap(),
        timezone: "Asia/Bangkok".into(),
        latitude: 16.05,
        longitude: 101.28,
        altitude_m: 0.0,
    };
    let chart = compute(&ChartRequest::new(birth, Track::Vedic)).unwrap();
    let ayanamsha = chart.meta.ayanamsha.expect("ayanamsha recorded");
    assert!(
        (23.0..24.5).contains(&ayanamsha),
        "ayanamsha was {ayanamsha}"
    );
    let sun = chart.position("Sun").unwrap();
    assert!(
        (sun.longitude - 112.6).abs() < 0.7,
        "sidereal sun was {}",
        sun.longitude
    );
    assert_eq!(sun.sign, "Cancer");
    let nakshatra = sun.nakshatra.as_ref().expect("nakshatra present");
    assert_eq!(nakshatra.name, "Ashlesha");
}
