use std::process::Command;

use now::Scenario;
use now::effect::{CannedProvider, DriftProvider};
use now::journal::{EffectCall, EffectResult, Entry, Journal, JournalError, Outcome};
use now::kernel::KernelError;
use now::store;

fn brief() -> Scenario {
    Scenario::brief(
        "Ship a deterministic agent kernel",
        now::scenario::DEFAULT_MODEL,
    )
}

fn canned_run() -> now::Run {
    now::run(&brief(), Box::new(CannedProvider)).expect("canned run")
}

#[test]
fn same_inputs_produce_identical_journals() {
    let first = canned_run();
    let second = canned_run();
    assert_eq!(first.state_hash(), second.state_hash());
    assert_eq!(first.journal.render(), second.journal.render());
    assert_eq!(first.outcome(), Outcome::Completed);
    assert_eq!(first.steps(), 6);
    assert_eq!(first.effects(), 2);
    assert!(first.state.artifacts.contains_key("note.md"));
}

#[test]
fn golden_canned_run_is_stable() {
    let run = canned_run();
    assert_eq!(
        run.state_hash(),
        "d966cca55c9a23efc16f2b369cf8b0e764f2fb9beacaad39665d8ce99f550ea9"
    );
}

#[test]
fn replay_reproduces_journal_bytes() {
    let run = canned_run();
    let replayed = now::replay(run.journal.clone()).expect("replay");
    assert_eq!(run.state_hash(), replayed.state_hash());
    assert_eq!(run.journal.render(), replayed.journal.render());
}

#[test]
fn different_effect_results_diverge() {
    let alpha = now::run(&brief(), Box::new(DriftProvider::new("alpha"))).expect("run a");
    let beta = now::run(&brief(), Box::new(DriftProvider::new("beta"))).expect("run b");
    assert_ne!(alpha.state_hash(), beta.state_hash());
    assert_ne!(alpha.journal.render(), beta.journal.render());
}

#[test]
fn replay_rejects_a_changed_call() {
    let run = canned_run();
    let mut tampered = Journal::new();
    for entry in run.journal.entries() {
        match entry {
            Entry::Effect {
                seq,
                call: EffectCall::Llm { model, .. },
                result,
            } => tampered.push(Entry::Effect {
                seq: *seq,
                call: EffectCall::Llm {
                    model: model.clone(),
                    prompt: "a different prompt".to_string(),
                },
                result: result.clone(),
            }),
            other => tampered.push(other.clone()),
        }
    }
    let error = now::replay(tampered).expect_err("tampered journal must fail");
    assert!(matches!(error, KernelError::EffectMismatch { seq: 0, .. }));
}

#[test]
fn replay_rejects_a_missing_end() {
    let run = canned_run();
    let mut truncated = Journal::new();
    for entry in run.journal.entries() {
        if !matches!(entry, Entry::End { .. }) {
            truncated.push(entry.clone());
        }
    }
    let error = now::replay(truncated).expect_err("missing end must fail");
    assert!(matches!(error, KernelError::MissingEnd));
}

#[test]
fn replay_rejects_unused_effects() {
    let run = canned_run();
    let mut extra = Journal::new();
    for entry in run.journal.entries() {
        if matches!(entry, Entry::End { .. }) {
            extra.push(Entry::Effect {
                seq: 2,
                call: EffectCall::Llm {
                    model: "canned".to_string(),
                    prompt: "never requested".to_string(),
                },
                result: EffectResult::Text {
                    text: "unused".to_string(),
                },
            });
        }
        extra.push(entry.clone());
    }
    let error = now::replay(extra).expect_err("unused effect must fail");
    assert!(matches!(
        error,
        KernelError::UnusedEffects {
            recorded: 3,
            used: 2
        }
    ));
}

#[test]
fn replay_rejects_a_future_schema() {
    let mut journal = Journal::new();
    journal.push(Entry::Boot {
        schema: 99,
        scenario: "brief".to_string(),
        goal: "x".to_string(),
        model: "canned".to_string(),
    });
    journal.push(Entry::End {
        outcome: Outcome::Completed,
        steps: 0,
        effects: 0,
        state_hash: "0".repeat(64),
    });
    let error = now::replay(journal).expect_err("future schema must fail");
    assert!(matches!(
        error,
        KernelError::UnsupportedSchema { found: 99, .. }
    ));
}

#[test]
fn load_rejects_a_broken_hash_chain() {
    let run = canned_run();
    let path = std::env::temp_dir().join(format!(
        "now-chain-{}-{}.jsonl",
        std::process::id(),
        std::thread::current().name().unwrap_or("test")
    ));
    store::save(&run.journal, &path).expect("save");
    let text = std::fs::read_to_string(&path).expect("read");
    let tampered = text.replacen("The plan is ready", "The plan is NOT ready", 1);
    std::fs::write(&path, tampered).expect("write");
    let error = store::load(&path).expect_err("tampered chain must fail");
    assert!(matches!(
        error,
        store::StoreError::Journal(JournalError::Chain { .. })
    ));
    let _ = std::fs::remove_file(path);
}

#[test]
fn demo_command_prints_pass() {
    let output = Command::new(env!("CARGO_BIN_EXE_now"))
        .arg("demo")
        .output()
        .expect("run now demo");
    assert!(
        output.status.success(),
        "now demo failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("PASS"), "unexpected output:\n{stdout}");
}

#[test]
#[ignore = "needs a local Ollama with the configured model"]
fn live_ollama_run_replays() {
    let scenario = Scenario::brief(
        "Explain deterministic replay for AI agents in one sentence.",
        "lfm3:1.7b",
    );
    let provider = now::ollama::Ollama::from_env().expect("ollama config");
    let run = now::run(&scenario, Box::new(provider)).expect("live run");
    let replayed = now::replay(run.journal.clone()).expect("replay");
    assert_eq!(run.state_hash(), replayed.state_hash());
    assert_eq!(run.journal.render(), replayed.journal.render());
}
