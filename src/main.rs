use std::path::{Path, PathBuf};
use std::process::ExitCode;

use now::Scenario;
use now::effect::{CannedProvider, DriftProvider, Provider};
use now::ollama::Ollama;
use now::scenario::DEFAULT_MODEL;
use now::store;
use now_astro::{BirthData, ChartRequest, Track};
use now_calc::symbolic::{self, SolveOutcome};
use now_calc::{evaluate, number};

const DEMO_GOAL: &str = "Ship a deterministic agent kernel";
const DEFAULT_GOAL: &str = "Draft a three-step plan for shipping a deterministic agent kernel.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match dispatch(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("now: {message}");
            ExitCode::FAILURE
        }
    }
}

fn dispatch(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        None | Some("help") | Some("--help") | Some("-h") => {
            print_help();
            Ok(())
        }
        Some("demo") => demo(),
        Some("run") => run_command(&args[1..]),
        Some("replay") => replay_command(&args[1..]),
        Some("calc") => calc_command(&args[1..]),
        Some("astro") => astro_command(&args[1..]),
        Some(other) => Err(format!("unknown command `{other}`; try `now help`")),
    }
}

fn run_command(args: &[String]) -> Result<(), String> {
    let mut provider = "canned".to_string();
    let mut model = DEFAULT_MODEL.to_string();
    let mut goal = DEFAULT_GOAL.to_string();
    let mut out = PathBuf::from(".now/runs");
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--provider" => provider = flag_value(args, &mut index, "--provider")?,
            "--model" => model = flag_value(args, &mut index, "--model")?,
            "--goal" => goal = flag_value(args, &mut index, "--goal")?,
            "--out" => out = PathBuf::from(flag_value(args, &mut index, "--out")?),
            other => return Err(format!("unknown run option `{other}`")),
        }
        index += 1;
    }

    let host: Box<dyn Provider> = match provider.as_str() {
        "canned" => Box::new(CannedProvider),
        "ollama" => Box::new(Ollama::from_env()?),
        other => return Err(format!("unknown provider `{other}` (use canned or ollama)")),
    };

    let run = now::run(&Scenario::brief(goal, model), host).map_err(|error| error.to_string())?;
    let hash = run.state_hash();
    let replayed = now::replay(run.journal.clone()).map_err(|error| error.to_string())?;
    let path = out.join(format!("{}.jsonl", hash.get(..12).unwrap_or(&hash)));
    store::save(&run.journal, &path).map_err(|error| error.to_string())?;

    println!(
        "run      scenario={} provider={}",
        run.state.scenario, provider
    );
    println!(
        "         outcome={:?} steps={} effects={}",
        run.outcome(),
        run.steps(),
        run.effects()
    );
    println!("state    {hash}");
    println!("journal  {}", path.display());
    if replayed.state_hash() == hash {
        println!("replay   ok");
    } else {
        return Err("self-replay produced a different state".to_string());
    }
    Ok(())
}

fn replay_command(args: &[String]) -> Result<(), String> {
    if args.len() != 1 {
        return Err("replay takes exactly one journal path".to_string());
    }
    let journal = store::load(Path::new(&args[0])).map_err(|error| error.to_string())?;
    let run = now::replay(journal).map_err(|error| error.to_string())?;
    println!("replay   ok");
    println!(
        "         outcome={:?} steps={} effects={}",
        run.outcome(),
        run.steps(),
        run.effects()
    );
    println!("state    {}", run.state_hash());
    Ok(())
}

fn demo() -> Result<(), String> {
    let scenario = Scenario::brief(DEMO_GOAL, DEFAULT_MODEL);
    let alpha = now::run(&scenario, Box::new(DriftProvider::new("alpha")))
        .map_err(|error| error.to_string())?;
    let beta = now::run(&scenario, Box::new(DriftProvider::new("beta")))
        .map_err(|error| error.to_string())?;
    let alpha_hash = alpha.state_hash();
    let beta_hash = beta.state_hash();

    println!("now — determinism demo");
    println!(
        "run A    host=drift:alpha steps={} effects={} state={alpha_hash}",
        alpha.steps(),
        alpha.effects()
    );
    println!(
        "run B    host=drift:beta  steps={} effects={} state={beta_hash}",
        beta.steps(),
        beta.effects()
    );
    if alpha_hash == beta_hash {
        return Err("two live runs matched; the drift host did not drift".to_string());
    }
    println!("control  live runs differ: yes");

    let replayed_alpha = now::replay(alpha.journal.clone()).map_err(|error| error.to_string())?;
    let replayed_beta = now::replay(beta.journal.clone()).map_err(|error| error.to_string())?;
    if replayed_alpha.state_hash() != alpha_hash || replayed_beta.state_hash() != beta_hash {
        return Err("replay produced a different state hash".to_string());
    }
    if replayed_alpha.journal.render() != alpha.journal.render()
        || replayed_beta.journal.render() != beta.journal.render()
    {
        return Err("replay produced a different journal".to_string());
    }
    println!("replay A state={alpha_hash} journal=identical");
    println!("replay B state={beta_hash} journal=identical");

    let out = PathBuf::from(".now/runs");
    let alpha_path = out.join("demo-alpha.jsonl");
    let beta_path = out.join("demo-beta.jsonl");
    store::save(&alpha.journal, &alpha_path).map_err(|error| error.to_string())?;
    store::save(&beta.journal, &beta_path).map_err(|error| error.to_string())?;
    println!("journal {}", alpha_path.display());
    println!("journal {}", beta_path.display());
    println!("PASS     both journals replayed byte for byte");
    Ok(())
}

fn flag_value(args: &[String], index: &mut usize, flag: &str) -> Result<String, String> {
    *index += 1;
    args.get(*index)
        .cloned()
        .ok_or_else(|| format!("{flag} needs a value"))
}

fn calc_command(args: &[String]) -> Result<(), String> {
    let Some(mode) = args.first().map(String::as_str) else {
        return Err("calc needs an expression or a mode".to_string());
    };
    match mode {
        "simplify" | "expand" | "factor" | "solve" | "diff" => {
            let expression = args
                .get(1)
                .ok_or_else(|| format!("calc {mode} needs an expression"))?;
            let variable = args.get(2).map(String::as_str).unwrap_or("x");
            let output = match mode {
                "simplify" => symbolic::simplify_text(expression),
                "expand" => symbolic::expand_text(expression),
                "factor" => symbolic::factor_text(expression, variable),
                "diff" => symbolic::diff_text(expression, variable),
                "solve" => symbolic::solve(expression, variable).map(|outcome| match outcome {
                    SolveOutcome::All => "all values".to_string(),
                    SolveOutcome::None => "no real solutions".to_string(),
                    SolveOutcome::Roots(roots) => roots
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", "),
                    SolveOutcome::Partial(roots) => format!(
                        "{} (partial: remaining factor has degree above two)",
                        roots
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                }),
                _ => unreachable!("mode is matched above"),
            };
            println!("{}", output.map_err(|error| error.to_string())?);
            Ok(())
        }
        "eval" => {
            let expression = args
                .get(1)
                .ok_or_else(|| "calc eval needs an expression".to_string())?;
            let value = evaluate(expression).map_err(|error| error.to_string())?;
            println!("{}", value.display);
            Ok(())
        }
        "factorint" => {
            let value = number::parse_int(required(args, 1, "factorint")?)
                .map_err(|error| error.to_string())?;
            let negative = value < num_bigint::BigInt::from(0);
            let factors = number::factor_integer(&value);
            let rendered = number::render_factors(&factors);
            println!("{}{}", if negative { "-1 * " } else { "" }, rendered);
            Ok(())
        }
        "totient" => {
            let value = number::parse_int(required(args, 1, "totient")?)
                .map_err(|error| error.to_string())?;
            println!("{}", number::totient(&value));
            Ok(())
        }
        "divisors" => {
            let value = number::parse_int(required(args, 1, "divisors")?)
                .map_err(|error| error.to_string())?;
            println!(
                "{}",
                number::divisors(&value)
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            Ok(())
        }
        "factorial" => {
            let value = required(args, 1, "factorial")?
                .parse::<u32>()
                .map_err(|_| "factorial needs a non-negative integer".to_string())?;
            println!("{}", number::factorial(value));
            Ok(())
        }
        "binomial" => {
            let n = required(args, 1, "binomial")?
                .parse::<u32>()
                .map_err(|_| "binomial needs two non-negative integers".to_string())?;
            let k = required(args, 2, "binomial")?
                .parse::<u32>()
                .map_err(|_| "binomial needs two non-negative integers".to_string())?;
            println!("{}", number::binomial(n, k));
            Ok(())
        }
        "modpow" => {
            let base = number::parse_int(required(args, 1, "modpow")?)
                .map_err(|error| error.to_string())?;
            let exponent = number::parse_int(required(args, 2, "modpow")?)
                .map_err(|error| error.to_string())?;
            let modulus = number::parse_int(required(args, 3, "modpow")?)
                .map_err(|error| error.to_string())?;
            let value =
                number::mod_pow(&base, &exponent, &modulus).map_err(|error| error.to_string())?;
            println!("{value}");
            Ok(())
        }
        _ => {
            if args.len() != 1 {
                return Err("calc takes one expression or a mode".to_string());
            }
            println!(
                "{}",
                symbolic::simplify_text(mode).map_err(|error| error.to_string())?
            );
            Ok(())
        }
    }
}

fn required<'a>(args: &'a [String], index: usize, mode: &str) -> Result<&'a str, String> {
    args.get(index)
        .map(String::as_str)
        .ok_or_else(|| format!("calc {mode} is missing an argument"))
}

fn astro_command(args: &[String]) -> Result<(), String> {
    let Some(track_name) = args.first() else {
        return Err("astro needs a track: western, vedic, bazi, or hd".to_string());
    };
    let track = Track::parse(track_name)
        .ok_or_else(|| format!("unknown track '{track_name}'; use western, vedic, bazi, or hd"))?;
    let mut date = None;
    let mut time = None;
    let mut timezone = None;
    let mut latitude = None;
    let mut longitude = None;
    let mut altitude = 0.0;
    let mut house = None;
    let mut ayanamsha = None;
    let mut gender = None;
    let mut true_solar = false;
    let mut stars = false;
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--date" => date = Some(flag_value(args, &mut index, "--date")?),
            "--time" => time = Some(flag_value(args, &mut index, "--time")?),
            "--tz" => timezone = Some(flag_value(args, &mut index, "--tz")?),
            "--lat" => {
                latitude = Some(parse_coordinate(
                    &flag_value(args, &mut index, "--lat")?,
                    90.0,
                    "latitude",
                )?)
            }
            "--lon" => {
                longitude = Some(parse_coordinate(
                    &flag_value(args, &mut index, "--lon")?,
                    180.0,
                    "longitude",
                )?)
            }
            "--alt" => {
                altitude = flag_value(args, &mut index, "--alt")?
                    .parse()
                    .map_err(|_| "altitude must be a number".to_string())?
            }
            "--house" => house = Some(flag_value(args, &mut index, "--house")?),
            "--ayanamsha" => ayanamsha = Some(flag_value(args, &mut index, "--ayanamsha")?),
            "--gender" => gender = Some(flag_value(args, &mut index, "--gender")?),
            "--true-solar" => true_solar = true,
            "--stars" => stars = true,
            other => return Err(format!("unknown astro option '{other}'")),
        }
        index += 1;
    }
    let birth = BirthData {
        date: parse_date(date.as_deref().ok_or("astro needs --date YYYY-MM-DD")?)?,
        time: parse_time(time.as_deref().ok_or("astro needs --time HH:MM")?)?,
        timezone: timezone.ok_or("astro needs --tz, for example Asia/Bangkok")?,
        latitude: latitude.ok_or("astro needs --lat")?,
        longitude: longitude.ok_or("astro needs --lon")?,
        altitude_m: altitude,
    };
    let mut request = ChartRequest::new(birth, track);
    if let Some(house) = house {
        request.options.house_system = house;
    }
    if let Some(ayanamsha) = ayanamsha {
        request.options.ayanamsha = ayanamsha;
    }
    if let Some(gender) = gender {
        request.options.gender = gender;
    }
    request.options.true_solar = true_solar;
    request.options.include_stars = stars;
    let chart = now_astro::compute(&request).map_err(|error| error.to_string())?;
    println!(
        "{}",
        serde_json::to_string_pretty(&chart).map_err(|error| error.to_string())?
    );
    Ok(())
}

fn parse_date(input: &str) -> Result<chrono::NaiveDate, String> {
    chrono::NaiveDate::parse_from_str(input, "%Y-%m-%d")
        .map_err(|_| format!("date '{input}' is not YYYY-MM-DD"))
}

fn parse_time(input: &str) -> Result<chrono::NaiveTime, String> {
    chrono::NaiveTime::parse_from_str(input, "%H:%M")
        .or_else(|_| chrono::NaiveTime::parse_from_str(input, "%H:%M:%S"))
        .map_err(|_| format!("time '{input}' is not HH:MM or HH:MM:SS"))
}

fn parse_coordinate(input: &str, limit: f64, label: &str) -> Result<f64, String> {
    let value: f64 = input
        .parse()
        .map_err(|_| format!("{label} '{input}' is not a number"))?;
    if !value.is_finite() || value.abs() > limit {
        return Err(format!("{label} must be between -{limit} and {limit}"));
    }
    Ok(value)
}

fn print_help() {
    println!(
        "now — a deterministic agent kernel

usage:
  now demo                                  prove replay with a drifting host
  now run [options]                         run, self-replay, and save a journal
      --provider canned|ollama              host for model calls (default canned)
      --model NAME                          model id (default {DEFAULT_MODEL})
      --goal TEXT                           task for the agents
      --out DIR                             journal directory (default .now/runs)
  now replay <journal>                      replay a journal and verify it
  now calc <expr>                           simplify exactly (rational, symbolic)
  now calc expand|factor|solve|diff <expr> [var]   symbolic algebra
  now calc eval <expr>                      exact decimal evaluation
  now calc factorint|totient|divisors|factorial <n>
  now calc binomial <n> <k> | modpow <b> <e> <m>
  now astro western|vedic|bazi|hd [options]  natal chart as JSON
      --date YYYY-MM-DD --time HH:MM --tz Asia/Bangkok --lat 16.05 --lon 101.28
      [--house placidus] [--ayanamsha lahiri] [--gender male] [--true-solar] [--stars]
  now help                                  this text"
    );
}
