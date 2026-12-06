use std::process::Command;

fn run(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_now"))
        .args(args)
        .output()
        .expect("run now");
    assert!(
        output.status.success(),
        "now {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

#[test]
fn calc_expands_and_factors_exactly() {
    assert_eq!(run(&["calc", "2^100"]), "1267650600228229401496703205376");
    assert_eq!(
        run(&["calc", "expand", "(x + 1)^3"]),
        "x^3 + 3*x^2 + 3*x + 1"
    );
    assert_eq!(
        run(&["calc", "factor", "x^3 - 6*x^2 + 11*x - 6"]),
        "(x - 3)*(x - 2)*(x - 1)"
    );
    assert_eq!(run(&["calc", "solve", "x^2 - 5*x + 6 = 0"]), "2, 3");
    assert_eq!(run(&["calc", "diff", "x^3 + sin(x)"]), "3*x^2 + cos(x)");
    assert_eq!(run(&["calc", "factorint", "360"]), "2^3 * 3^2 * 5");
    assert_eq!(run(&["calc", "modpow", "7", "100", "13"]), "9");
    assert_eq!(
        run(&["calc", "binomial", "100", "50"]),
        "100891344545564193334812497256"
    );
}

#[test]
fn calc_solves_olympiad_identities() {
    assert_eq!(
        run(&["calc", "expand", "(x + y)*(x^2 - x*y + y^2)"]),
        "x^3 + y^3"
    );
    assert_eq!(run(&["calc", "solve", "x^2 - 2 = 0"]), "-sqrt(2), sqrt(2)");
    assert_eq!(
        run(&["calc", "factor", "12*x^2 - 7*x + 1"]),
        "(3*x - 1)*(4*x - 1)"
    );
}

#[test]
fn astro_western_cli_returns_a_full_chart() {
    let output = run(&[
        "astro",
        "western",
        "--date",
        "1992-08-08",
        "--time",
        "16:49",
        "--tz",
        "Asia/Bangkok",
        "--lat",
        "16.05",
        "--lon",
        "101.28",
    ]);
    let chart: serde_json::Value = serde_json::from_str(&output).expect("json chart");
    assert_eq!(chart["track"], "western");
    assert_eq!(chart["positions"].as_array().unwrap().len(), 12);
    assert_eq!(chart["houses"].as_array().unwrap().len(), 12);
    let sun = chart["positions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|position| position["body"] == "Sun")
        .expect("sun");
    assert_eq!(sun["sign"], "Leo");
    assert!((sun["longitude"].as_f64().unwrap() - 136.2).abs() < 0.6);
}

#[test]
fn astro_all_four_tracks_agree_with_the_reference_birth() {
    let common = [
        "--date",
        "1992-08-08",
        "--time",
        "16:49",
        "--tz",
        "Asia/Bangkok",
        "--lat",
        "16.05",
        "--lon",
        "101.28",
    ];
    let bazi = run(&[&["astro", "bazi"], common.as_slice()].concat());
    let bazi: serde_json::Value = serde_json::from_str(&bazi).expect("bazi json");
    assert_eq!(bazi["details"]["year_pillar"], "壬申");
    assert_eq!(bazi["details"]["month_pillar"], "戊申");
    assert_eq!(bazi["details"]["luck_pillars"].as_array().unwrap().len(), 8);

    let vedic = run(&[&["astro", "vedic"], common.as_slice()].concat());
    let vedic: serde_json::Value = serde_json::from_str(&vedic).expect("vedic json");
    let ayanamsha = vedic["meta"]["ayanamsha"].as_f64().expect("ayanamsha");
    assert!((23.0..24.5).contains(&ayanamsha));
    assert!(vedic["details"]["panchanga"]["paksha"].as_str().is_some());

    let hd = run(&[&["astro", "hd"], common.as_slice()].concat());
    let hd: serde_json::Value = serde_json::from_str(&hd).expect("hd json");
    assert_eq!(hd["details"]["hd_type"], "Projector");
    assert_eq!(hd["details"]["profile"], "4/6");
    assert_eq!(hd["details"]["activations"].as_array().unwrap().len(), 26);
}
