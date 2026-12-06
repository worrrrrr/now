use chrono::{NaiveDate, NaiveTime};
use now_astro::{BirthData, compute_bazi};

#[test]
fn reference_birth_produces_ren_shen_year_and_wu_shen_month_pillars() {
    let birth = BirthData {
        date: NaiveDate::from_ymd_opt(1992, 8, 8).unwrap(),
        time: NaiveTime::from_hms_opt(16, 49, 0).unwrap(),
        timezone: "Asia/Bangkok".into(),
        latitude: 16.05,
        longitude: 101.28,
        altitude_m: 0.0,
    };
    let chart = compute_bazi(&birth).unwrap();
    assert_eq!(chart.year_pillar, "壬申");
    assert_eq!(chart.month_pillar, "戊申");
    assert_eq!(chart.day_pillar.chars().count(), 2);
    assert_eq!(chart.hour_pillar.chars().count(), 2);
    assert_eq!(chart.elements.values().sum::<u8>(), 8);
}
