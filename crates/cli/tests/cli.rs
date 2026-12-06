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

fn run_output(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_now"))
        .args(args)
        .output()
        .expect("run now")
}

#[test]
fn ask_routes_thai_calc_without_a_model() {
    let output = run_output(&["ask", "แก้สมการ x^2 - 5*x + 6 = 0", "--no-db"]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("calc.solve"), "{stdout}");
    assert!(stdout.contains("2, 3"), "{stdout}");
}

#[test]
fn ask_routes_thai_astro_and_prints_a_chart() {
    let output = run_output(&[
        "ask",
        "ดูดวง 1992-08-08 16:49",
        "--tz",
        "Asia/Bangkok",
        "--lat",
        "16.05",
        "--lon",
        "101.28",
        "--no-db",
    ]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("astro.western"), "{stdout}");
    assert!(stdout.contains("\"sign\": \"Leo\""), "{stdout}");
}

#[test]
fn ask_requests_missing_birth_fields() {
    let output = run_output(&["ask", "ดูดวง 1992-08-08 16:49", "--no-db"]);
    assert_eq!(output.status.code(), Some(2));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("missing: tz, lat, lon"), "{stdout}");
}

#[test]
fn route_shows_the_decision_without_running_it() {
    let output = run_output(&["route", "แยกตัวประกอบ x^2 - 1"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("calc.factor"), "{stdout}");
    assert!(
        !stdout.contains("(x + 1)*(x - 1)"),
        "route must not execute: {stdout}"
    );
}

#[test]
fn ask_persists_turns_and_history_reads_them_back() {
    let dir = std::env::temp_dir().join(format!("now-cli-db-{}", std::process::id()));
    let db = dir.join("now.db");
    let db_text = db.to_string_lossy().to_string();
    let output = run_output(&["ask", "2 + 2", "--session", "test", "--db", &db_text]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let history = run_output(&["history", "--session", "test", "--db", &db_text]);
    assert!(history.status.success());
    let stdout = String::from_utf8_lossy(&history.stdout);
    assert!(stdout.contains("2 + 2"), "{stdout}");
    assert!(stdout.contains("4"), "{stdout}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn ask_json_reports_route_and_answer() {
    let output = run_output(&["ask", "solve x^2 - 1 = 0", "--json", "--no-db"]);
    assert!(output.status.success());
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).expect("json answer");
    assert_eq!(json["route"]["tool"], "calc.solve");
    assert_eq!(json["route"]["execution"], "direct");
    assert_eq!(json["answer"], "-1, 1");
}

#[test]
fn demo_command_prints_pass() {
    let output = run_output(&["demo"]);
    assert!(
        output.status.success(),
        "now demo failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("PASS"), "unexpected output:\n{stdout}");
}

#[test]
fn ask_resolves_place_to_lat_lon_and_timezone() {
    let output = run_output(&[
        "ask",
        "ดูดวง 1992-08-08 16:49",
        "--place",
        "Bangkok",
        "--no-db",
    ]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("astro.western"), "{stdout}");
    assert!(stdout.contains("\"sign\": \"Leo\""), "{stdout}");
}

#[test]
fn ask_finds_a_thai_city_inside_the_sentence() {
    let output = run_output(&["ask", "ดูดวงที่เชียงใหม่ 1992-08-08 16:49", "--no-db"]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("astro.western"), "{stdout}");
}

#[test]
fn saved_place_is_reused_for_later_turns() {
    let dir = std::env::temp_dir().join(format!("now-cli-place-{}", std::process::id()));
    let db = dir.join("now.db");
    let db_text = db.to_string_lossy().to_string();

    let first = run_output(&[
        "ask",
        "ดูดวง 1992-08-08 16:49",
        "--place",
        "Chiang Mai",
        "--session",
        "geo",
        "--db",
        &db_text,
    ]);
    assert!(
        first.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&first.stderr)
    );

    let second = run_output(&[
        "ask",
        "ดูดวง 1992-08-08 16:49",
        "--session",
        "geo",
        "--db",
        &db_text,
    ]);
    assert!(
        second.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    let stdout = String::from_utf8_lossy(&second.stdout);
    assert!(stdout.contains("astro.western"), "{stdout}");

    let place = run_output(&["place", "--session", "geo", "--db", &db_text]);
    assert!(place.status.success());
    let stdout = String::from_utf8_lossy(&place.stdout);
    assert!(stdout.contains("Chiang Mai, Thailand"), "{stdout}");
    assert!(stdout.contains("Asia/Bangkok"), "{stdout}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn unknown_place_is_an_error() {
    let output = run_output(&[
        "ask",
        "ดูดวง 1992-08-08 16:49",
        "--place",
        "Nowhereville",
        "--no-db",
    ]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unknown place"), "{stderr}");
}

#[test]
fn clear_math_bypasses_the_agent_and_keeps_the_tool_output() {
    let output = run_output(&["ask", "3^x = x^9", "--no-db"]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("calc.solve"), "{stdout}");
    assert!(stdout.contains("direct"), "{stdout}");
    assert!(stdout.contains("numeric roots"), "{stdout}");
    assert!(stdout.contains("27"), "{stdout}");
}
