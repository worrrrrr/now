use std::path::{Path, PathBuf};
use std::process::ExitCode;

use now::Scenario;
use now::effect::{CannedProvider, DriftProvider, Provider};
use now::ollama::Ollama;
use now::scenario::DEFAULT_MODEL;
use now::store;
use now_agent::{Decision, Options, Router};
use now_command::parse_slash;
use now_context::{Context, Domain};
use now_db::{Profile, Store};

const DEMO_GOAL: &str = "Ship a deterministic agent kernel";
const DEFAULT_GOAL: &str = "Draft a three-step plan for shipping a deterministic agent kernel.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match dispatch(&args) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("now: {message}");
            ExitCode::FAILURE
        }
    }
}

fn dispatch(args: &[String]) -> Result<ExitCode, String> {
    match args.first().map(String::as_str) {
        None | Some("help") | Some("--help") | Some("-h") => {
            print_help();
            Ok(ExitCode::SUCCESS)
        }
        Some("version") | Some("--version") | Some("-V") => {
            println!("now {}", env!("CARGO_PKG_VERSION"));
            Ok(ExitCode::SUCCESS)
        }
        Some("backup") => backup_command(&args[1..]).map(|()| ExitCode::SUCCESS),
        Some("demo") => demo().map(|()| ExitCode::SUCCESS),
        Some("run") => run_command(&args[1..]).map(|()| ExitCode::SUCCESS),
        Some("replay") => replay_command(&args[1..]).map(|()| ExitCode::SUCCESS),
        Some("calc") => {
            if args.len() < 2 {
                return Err("calc needs an expression".to_string());
            }
            run_slash(&format!("calc {}", args[1..].join(" ")))?;
            Ok(ExitCode::SUCCESS)
        }
        Some("astro") => {
            if args.len() < 2 {
                return Err("astro needs a track".to_string());
            }
            run_slash(&format!("astro {}", args[1..].join(" ")))?;
            Ok(ExitCode::SUCCESS)
        }
        Some("ask") => ask_command(&args[1..]),
        Some("route") => route_command(&args[1..]),
        Some("tools") => {
            for (name, summary) in Router::new().registry().list() {
                println!("{name:<16} {summary}");
            }
            Ok(ExitCode::SUCCESS)
        }
        Some("history") => history_command(&args[1..]).map(|()| ExitCode::SUCCESS),
        Some("place") => place_command(&args[1..]).map(|()| ExitCode::SUCCESS),
        Some(other) => Err(format!("unknown command `{other}`; try `now help`")),
    }
}

fn run_slash(command: &str) -> Result<(), String> {
    let invocation = parse_slash(&format!("/{command}"))
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "expected a slash command".to_string())?;
    let registry = now_command::Registry::builtin();
    let output = registry
        .run(&invocation.tool, &invocation.args)
        .map_err(|error| error.to_string())?;
    println!("{}", output.text);
    Ok(())
}

struct AskArgs {
    input: String,
    options: Options,
    session: String,
    db: PathBuf,
    json: bool,
    no_db: bool,
    place: Option<String>,
}

fn parse_ask_args(args: &[String]) -> Result<AskArgs, String> {
    let mut input_parts = Vec::new();
    let mut timezone = None;
    let mut latitude = None;
    let mut longitude = None;
    let mut session = "default".to_string();
    let mut db = Store::default_path();
    let mut json = false;
    let mut no_db = false;
    let mut place = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--tz" => timezone = Some(flag_value(args, &mut index, "--tz")?),
            "--lat" => {
                latitude = Some(
                    flag_value(args, &mut index, "--lat")?
                        .parse()
                        .map_err(|_| "--lat must be a number".to_string())?,
                )
            }
            "--lon" => {
                longitude = Some(
                    flag_value(args, &mut index, "--lon")?
                        .parse()
                        .map_err(|_| "--lon must be a number".to_string())?,
                )
            }
            "--session" => session = flag_value(args, &mut index, "--session")?,
            "--db" => db = PathBuf::from(flag_value(args, &mut index, "--db")?),
            "--place" => place = Some(flag_value(args, &mut index, "--place")?),
            "--json" => json = true,
            "--no-db" => no_db = true,
            other if other.starts_with("--") => {
                return Err(format!("unknown ask option '{other}'"));
            }
            other => input_parts.push(other.to_string()),
        }
        index += 1;
    }
    if input_parts.is_empty() {
        return Err("ask needs text".to_string());
    }
    Ok(AskArgs {
        input: input_parts.join(" "),
        options: Options {
            timezone,
            latitude,
            longitude,
            place: None,
        },
        session,
        db,
        json,
        no_db,
        place,
    })
}

fn ask_command(args: &[String]) -> Result<ExitCode, String> {
    let args = parse_ask_args(args)?;
    let router = Router::new();
    let mut store = if args.no_db {
        None
    } else {
        Some(Store::open(&args.db).map_err(|error| error.to_string())?)
    };

    let mut options = args.options;
    if let Some(query) = &args.place {
        let place = now_geo::resolve(query).map_err(|error| error.to_string())?;
        options.timezone.get_or_insert(place.timezone.clone());
        options.latitude.get_or_insert(place.latitude);
        options.longitude.get_or_insert(place.longitude);
        options.place = Some(place.label());
        if let Some(store) = &mut store {
            let profile = Profile {
                place: place.label(),
                timezone: place.timezone,
                latitude: place.latitude,
                longitude: place.longitude,
            };
            store
                .save_profile(&args.session, &profile)
                .map_err(|error| error.to_string())?;
        }
    } else if let Some(store) = &store
        && let Some(profile) = store
            .profile(&args.session)
            .map_err(|error| error.to_string())?
    {
        options.timezone.get_or_insert(profile.timezone);
        options.latitude.get_or_insert(profile.latitude);
        options.longitude.get_or_insert(profile.longitude);
        options.place = Some(profile.place);
    }

    let context = match &store {
        Some(store) => Context {
            last_domain: store
                .last_domain(&args.session)
                .map_err(|error| error.to_string())?
                .and_then(|domain| Domain::parse(&domain)),
            session: Some(args.session.clone()),
        },
        None => Context::default(),
    };

    let outcome = router.answer(&args.input, &context, &options);
    let route_json = outcome.route_json().to_string();
    let text = outcome.answer();
    let code = match outcome.status_code() {
        0 => ExitCode::SUCCESS,
        1 => ExitCode::FAILURE,
        _ => ExitCode::from(2),
    };

    if let Some(store) = &mut store {
        store
            .record(&args.session, &args.input, &route_json, &text)
            .map_err(|error| error.to_string())?;
    }

    if args.json {
        let route: serde_json::Value =
            serde_json::from_str(&route_json).map_err(|error| error.to_string())?;
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "route": route,
                "answer": text,
            }))
            .map_err(|error| error.to_string())?
        );
    } else {
        println!("route   {}", outcome.route_line());
        println!("answer  {text}");
    }
    Ok(code)
}

fn route_command(args: &[String]) -> Result<ExitCode, String> {
    let args = parse_ask_args(args)?;
    let router = Router::new();
    let decision = router.route(&args.input, &Context::default(), &args.options);
    let route_json = decision_json(&decision);
    if args.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&route_json).map_err(|error| error.to_string())?
        );
        Ok(ExitCode::SUCCESS)
    } else {
        match decision {
            Decision::Execute(route) => {
                println!(
                    "route  {}  confidence={}  source={}  reason={}",
                    route.tool, route.confidence, route.source, route.reason
                );
                let args = route
                    .args
                    .iter()
                    .map(|(key, value)| format!("{key}={value}"))
                    .collect::<Vec<_>>()
                    .join("  ");
                if !args.is_empty() {
                    println!("args   {args}");
                }
                Ok(ExitCode::SUCCESS)
            }
            Decision::Clarify { reason, candidates } => {
                println!("clarify  {reason}");
                for candidate in candidates {
                    println!(
                        "candidate  {}  confidence={}",
                        candidate.tool, candidate.confidence
                    );
                }
                Ok(ExitCode::from(2))
            }
            Decision::NeedsInput { tool, missing } => {
                println!("needs input  {}  missing={}", tool, missing.join(", "));
                Ok(ExitCode::from(2))
            }
        }
    }
}

fn decision_json(decision: &Decision) -> serde_json::Value {
    match decision {
        Decision::Execute(route) => serde_json::json!({
            "route": route,
            "args": route.args,
        }),
        Decision::Clarify { reason, candidates } => serde_json::json!({
            "decision": "clarify",
            "reason": reason,
            "candidates": candidates,
        }),
        Decision::NeedsInput { tool, missing } => serde_json::json!({
            "decision": "needs_input",
            "tool": tool,
            "missing": missing,
        }),
    }
}

fn backup_command(args: &[String]) -> Result<(), String> {
    let path = args
        .first()
        .ok_or_else(|| "backup needs a target path".to_string())?;
    if args.len() > 1 {
        return Err("backup takes exactly one target path".to_string());
    }
    let path = PathBuf::from(path);
    if path.exists() {
        return Err(format!("backup target already exists: {}", path.display()));
    }
    let store = Store::open_default().map_err(|error| error.to_string())?;
    store.backup(&path).map_err(|error| error.to_string())?;
    println!("backup   {}", path.display());
    Ok(())
}

fn place_command(args: &[String]) -> Result<(), String> {
    let mut session = "default".to_string();
    let mut db = PathBuf::from(".now/now.db");
    let mut set = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--session" => session = flag_value(args, &mut index, "--session")?,
            "--db" => db = PathBuf::from(flag_value(args, &mut index, "--db")?),
            "set" => {
                let mut parts = Vec::new();
                index += 1;
                while index < args.len() && !args[index].starts_with("--") {
                    parts.push(args[index].clone());
                    index += 1;
                }
                if parts.is_empty() {
                    return Err("place set needs a place name".to_string());
                }
                set = Some(parts.join(" "));
                index -= 1;
            }
            other => return Err(format!("unknown place option '{other}'")),
        }
        index += 1;
    }

    let mut store = Store::open(&db).map_err(|error| error.to_string())?;
    if let Some(query) = set {
        let place = now_geo::resolve(&query).map_err(|error| error.to_string())?;
        let profile = Profile {
            place: place.label(),
            timezone: place.timezone.clone(),
            latitude: place.latitude,
            longitude: place.longitude,
        };
        store
            .save_profile(&session, &profile)
            .map_err(|error| error.to_string())?;
        println!(
            "saved  {}  {:.4}, {:.4}  {}",
            profile.place, profile.latitude, profile.longitude, profile.timezone
        );
        return Ok(());
    }
    match store.profile(&session).map_err(|error| error.to_string())? {
        Some(profile) => println!(
            "{}  {:.4}, {:.4}  {}",
            profile.place, profile.latitude, profile.longitude, profile.timezone
        ),
        None => println!("no saved place for session '{session}'"),
    }
    Ok(())
}

fn history_command(args: &[String]) -> Result<(), String> {
    let mut session = "default".to_string();
    let mut db = PathBuf::from(".now/now.db");
    let mut limit = 20u32;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--session" => session = flag_value(args, &mut index, "--session")?,
            "--db" => db = PathBuf::from(flag_value(args, &mut index, "--db")?),
            "--limit" => {
                limit = flag_value(args, &mut index, "--limit")?
                    .parse()
                    .map_err(|_| "--limit must be a positive integer".to_string())?
            }
            other => return Err(format!("unknown history option '{other}'")),
        }
        index += 1;
    }
    let store = Store::open(&db).map_err(|error| error.to_string())?;
    let turns = store
        .history(&session, limit)
        .map_err(|error| error.to_string())?;
    for turn in turns {
        let first_line = turn.output.lines().next().unwrap_or("");
        println!(
            "{:>3}  {}  {}  -> {}",
            turn.seq, turn.created_at, turn.input, first_line
        );
    }
    Ok(())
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
            other => return Err(format!("unknown run option '{other}'")),
        }
        index += 1;
    }

    let host: Box<dyn Provider> = match provider.as_str() {
        "canned" => Box::new(CannedProvider),
        "ollama" => Box::new(Ollama::from_env()?),
        other => return Err(format!("unknown provider '{other}' (use canned or ollama)")),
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

fn print_help() {
    println!(
        "now — deterministic agent kernel and zero-token router

usage:
  now ask <text> [options]                  route and answer without an LLM
      --tz Asia/Bangkok --lat 16.05 --lon 101.28
      --session NAME                      session for context and history
      --db PATH                           SQLite path (default: per-user data dir)
      --json                              print route and answer as JSON
      --no-db                             do not persist this turn
      --place NAME                        resolve lat/lon and timezone offline
  now route <text> [options]                show the decision only
  now place [set <name>] [--session NAME]   show or save the session birthplace
  now tools                                 list deterministic tools
  now history [--session NAME] [--limit N] [--db PATH]
  now calc <expr>                           symbolic simplify (exact)
  now calc expand|factor|solve|diff <expr> [--var V]
  now calc eval <expr>                      decimal evaluation
  now calc factorint|totient|divisors|factorial <n>
  now calc binomial <n> <k> | modpow <b> <e> <m>
  now astro western|vedic|bazi|hd [options] chart as JSON
      --date YYYY-MM-DD --time HH:MM --tz Asia/Bangkok --lat 16.05 --lon 101.28
      [--house placidus] [--ayanamsha lahiri] [--gender male] [--true-solar] [--stars]
  now demo                                  prove journal replay
  now run [--provider canned|ollama] [--model NAME] [--goal TEXT]
  now replay <journal>
  now help"
    );
}
