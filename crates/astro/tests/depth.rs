use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use now_astro::{
    BirthData, ChartRequest, Track, annual_pillar, composite, compute, compute_bazi,
    compute_bazi_with_options, compute_human_design, gochara, progressed, solar_return, synastry,
    transits,
};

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
fn western_details_include_phase_dignities_patterns_and_stars() {
    let mut request = ChartRequest::new(reference(), Track::Western);
    request.options.include_stars = true;
    let chart = compute(&request).unwrap();
    assert!(matches!(
        chart.details["sect"].as_str(),
        Some("day" | "night")
    ));
    assert!(chart.details["lunar_phase"]["name"].is_string());
    assert!(
        chart.details["lunar_phase"]["illumination"]
            .as_f64()
            .unwrap()
            >= 0.0
    );
    assert!(chart.details["dignities"].as_array().unwrap().len() >= 10);
    assert!(chart.details["patterns"].is_array());
    assert!(chart.details["fixed_stars"].is_array());
    assert_eq!(chart.meta.house_system, "placidus");
}

#[test]
fn house_system_and_ayanamsha_options_change_the_chart() {
    let mut request = ChartRequest::new(reference(), Track::Western);
    request.options.house_system = "whole_sign".into();
    let chart = compute(&request).unwrap();
    assert_eq!(chart.meta.house_system, "whole_sign");
    assert_eq!(chart.houses.len(), 12);

    let mut vedic = ChartRequest::new(reference(), Track::Vedic);
    vedic.options.ayanamsha = "raman".into();
    let chart = compute(&vedic).unwrap();
    assert_eq!(chart.details["ayanamsha"], "raman");
    assert!(chart.meta.ayanamsha.unwrap() > 21.0);
}

#[test]
fn vedic_details_include_panchanga_dasha_and_navamsa() {
    let chart = compute(&ChartRequest::new(reference(), Track::Vedic)).unwrap();
    assert!(chart.details["panchanga"]["tithi"].is_string());
    assert!(chart.details["panchanga"]["karana"].is_string());
    assert!(chart.details["panchanga"]["yoga"].is_string());
    assert_eq!(chart.details["vimshottari"].as_array().unwrap().len(), 9);
    assert!(chart.details["navamsa"]["Sun"].is_string());
    assert_eq!(chart.meta.house_system, "whole_sign");
}

#[test]
fn bazi_details_include_hidden_stems_ten_gods_and_luck_pillars() {
    let chart = compute_bazi(&reference()).unwrap();
    assert_eq!(chart.day_master.chars().count(), 2);
    assert!(!chart.hidden_stems["year"].is_empty());
    assert!(!chart.ten_gods.is_empty());
    assert_eq!(chart.luck_pillars.len(), 8);
    assert!(chart.luck_pillars[0].start_age >= 0.0);
    assert!(chart.ten_gods.values().any(|value| value.contains("(")));
}

#[test]
fn human_design_details_include_strategy_definition_and_cross() {
    let chart = compute_human_design(&reference()).unwrap();
    assert!(!chart.strategy.is_empty());
    assert!(!chart.signature.is_empty());
    assert!(!chart.not_self.is_empty());
    assert!(matches!(
        chart.definition.as_str(),
        "None" | "Single" | "Split" | "Triple Split" | "Quad Split"
    ));
    assert!(chart.incarnation_cross.contains('|'));
}

fn second_birth() -> BirthData {
    BirthData {
        date: NaiveDate::from_ymd_opt(1990, 1, 15).unwrap(),
        time: NaiveTime::from_hms_opt(8, 30, 0).unwrap(),
        timezone: "Asia/Bangkok".into(),
        latitude: 13.75,
        longitude: 100.5,
        altitude_m: 0.0,
    }
}

fn instant() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2026-12-05T12:00:00Z")
        .unwrap()
        .with_timezone(&Utc)
}

#[test]
fn dasha_periods_carry_antardasha_subperiods() {
    let chart = compute(&ChartRequest::new(reference(), Track::Vedic)).unwrap();
    let periods = chart.details["vimshottari"].as_array().unwrap();
    for period in periods {
        let subs = period["subperiods"].as_array().unwrap();
        assert_eq!(subs.len(), 9);
        for sub in subs {
            assert_eq!(sub["subperiods"].as_array().unwrap().len(), 9);
        }
    }
}

#[test]
fn bazi_options_include_interactions_useful_god_and_annual_pillar() {
    let chart = compute_bazi_with_options(&reference(), "female", true).unwrap();
    assert_eq!(chart.luck_pillars.len(), 8);
    assert!(!chart.useful_god.is_empty());
    assert!(chart.hidden_stems.contains_key("hour"));
    assert_eq!(annual_pillar(2024), "甲辰");
    assert_eq!(annual_pillar(2025), "乙巳");
}

#[test]
fn forecast_engines_produce_verifiable_charts() {
    let at = instant();
    let natal = compute(&ChartRequest::new(reference(), Track::Western)).unwrap();
    let transit_report = transits(&reference(), at).unwrap();
    assert_eq!(transit_report.positions.len(), 12);
    assert!(!transit_report.to_natal.is_empty());

    let cross = synastry(&reference(), &second_birth()).unwrap();
    assert_eq!(cross.first.positions.len(), 12);
    assert_eq!(cross.second.positions.len(), 12);
    assert!(!cross.aspects.is_empty());

    let age_30 = progressed(&reference(), 30.0).unwrap();
    assert_eq!(age_30.positions.len(), 12);

    let returned = solar_return(&reference(), 2026).unwrap();
    let natal_sun = natal.position("Sun").unwrap().longitude;
    let return_sun = returned.position("Sun").unwrap().longitude;
    let mut delta = (return_sun - natal_sun).rem_euclid(360.0);
    if delta > 180.0 {
        delta -= 360.0;
    }
    assert!(delta.abs() < 0.01, "solar return Sun delta {delta}");

    let combined = composite(&reference(), &second_birth()).unwrap();
    assert_eq!(combined.positions.len(), 12);

    let gochara_positions = gochara(&reference(), at).unwrap();
    assert_eq!(gochara_positions.len(), 12);
    assert!(
        gochara_positions
            .iter()
            .all(|position| (1..=12).contains(&position.house_from_moon))
    );
}
