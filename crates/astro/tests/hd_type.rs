use chrono::{NaiveDate, NaiveTime};
use now_astro::{BirthData, compute_human_design};

#[test]
fn reference_birth_resolves_to_a_documented_type_and_authority() {
    let birth = BirthData {
        date: NaiveDate::from_ymd_opt(1992, 8, 8).unwrap(),
        time: NaiveTime::from_hms_opt(16, 49, 0).unwrap(),
        timezone: "Asia/Bangkok".into(),
        latitude: 16.05,
        longitude: 101.28,
        altitude_m: 0.0,
    };
    let chart = compute_human_design(&birth).unwrap();
    assert!(
        [
            "Generator",
            "Manifesting Generator",
            "Projector",
            "Manifestor",
            "Reflector"
        ]
        .contains(&chart.hd_type.as_str())
    );
    assert!(
        [
            "Emotional",
            "Sacral",
            "Splenic",
            "Ego",
            "Self-Projected",
            "Mental",
            "Lunar"
        ]
        .contains(&chart.authority.as_str())
    );
    assert_eq!(chart.activations.len(), 26);
    assert!(!chart.profile.is_empty());
}
