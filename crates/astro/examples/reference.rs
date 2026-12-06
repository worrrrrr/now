//! Prints the reference chart in all four tracks. Run:
//! cargo run -p now-astro --example reference

use chrono::{NaiveDate, NaiveTime};
use now_astro::{BirthData, ChartRequest, Track, compute};

fn main() {
    let birth = BirthData {
        date: NaiveDate::from_ymd_opt(1992, 8, 8).unwrap(),
        time: NaiveTime::from_hms_opt(16, 49, 0).unwrap(),
        timezone: "Asia/Bangkok".into(),
        latitude: 16.05,
        longitude: 101.28,
        altitude_m: 0.0,
    };
    for track in [
        Track::Western,
        Track::Vedic,
        Track::Bazi,
        Track::HumanDesign,
    ] {
        let chart = compute(&ChartRequest::new(birth.clone(), track)).unwrap();
        println!("== {} ==", track.as_str());
        for position in &chart.positions {
            println!(
                "{:<10} {:>9.4}  {:<11} {:>6.2}  house {:>2}  {}",
                position.body,
                position.longitude,
                position.sign,
                position.degree_in_sign,
                position.house,
                position
                    .nakshatra
                    .as_ref()
                    .map(|n| format!("{} pada {}", n.name, n.pada))
                    .unwrap_or_default()
            );
        }
        println!(
            "ASC {:.4}  MC {:.4}  JD {:.6}  ayanamsha {:?}",
            chart.angles.ascendant,
            chart.angles.midheaven,
            chart.julian_day_ut,
            chart.meta.ayanamsha
        );
        println!("aspects: {}", chart.aspects.len());
        if !chart.details.is_null() {
            println!("{}", serde_json::to_string_pretty(&chart.details).unwrap());
        }
        println!();
    }
}
