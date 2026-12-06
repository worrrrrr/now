//! The deterministic scheduler, effect boundary, and replay verifier.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::agent::{self, Action, Message, Process, Role, Status};
use crate::effect::{LlmRequest, Provider};
use crate::hash::hash_json;
use crate::journal::{EffectCall, EffectResult, Entry, Journal, JournalError, Outcome, SCHEMA};
use crate::scenario::Scenario;

pub const MAX_STEPS: u64 = 64;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KernelState {
    pub scenario: String,
    pub goal: String,
    pub model: String,
    pub steps: u64,
    pub effects: u64,
    pub processes: BTreeMap<u64, Process>,
    pub artifacts: BTreeMap<String, String>,
}

impl KernelState {
    fn boot(entry: &Entry) -> Result<Self, KernelError> {
        let Entry::Boot {
            schema,
            scenario,
            goal,
            model,
        } = entry
        else {
            return Err(KernelError::NotABoot);
        };
        if *schema != SCHEMA {
            return Err(KernelError::UnsupportedSchema {
                found: *schema,
                expected: SCHEMA,
            });
        }
        let mut processes = BTreeMap::new();
        match scenario.as_str() {
            "brief" => {
                processes.insert(0, Process::new(0, "planner", Role::Planner, goal.clone()));
                processes.insert(1, Process::new(1, "writer", Role::Writer, goal.clone()));
            }
            other => return Err(KernelError::UnknownScenario(other.to_string())),
        }
        Ok(Self {
            scenario: scenario.clone(),
            goal: goal.clone(),
            model: model.clone(),
            steps: 0,
            effects: 0,
            processes,
            artifacts: BTreeMap::new(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct Run {
    pub state: KernelState,
    pub journal: Journal,
}

impl Run {
    pub fn state_hash(&self) -> String {
        hash_json(&self.state)
    }

    pub fn steps(&self) -> u64 {
        self.state.steps
    }

    pub fn effects(&self) -> u64 {
        self.state.effects
    }

    pub fn outcome(&self) -> Outcome {
        if self
            .state
            .processes
            .values()
            .all(|process| process.status == Status::Done)
        {
            Outcome::Completed
        } else {
            Outcome::Stalled
        }
    }
}

enum Host {
    Live(Box<dyn Provider>),
    Replay { entries: Vec<Entry>, cursor: usize },
}

struct Kernel {
    state: KernelState,
    journal: Journal,
    host: Host,
}

/// Run a scenario against a live provider and record every effect.
pub fn run(scenario: &Scenario, provider: Box<dyn Provider>) -> Result<Run, KernelError> {
    let boot = Entry::Boot {
        schema: SCHEMA,
        scenario: scenario.name.clone(),
        goal: scenario.goal.clone(),
        model: scenario.model.clone(),
    };
    let state = KernelState::boot(&boot)?;
    let mut journal = Journal::new();
    journal.push(boot);
    Kernel {
        state,
        journal,
        host: Host::Live(provider),
    }
    .execute()
}

/// Replay a recorded journal. Fails unless the new journal is byte-identical.
pub fn replay(source: Journal) -> Result<Run, KernelError> {
    let entries: Vec<Entry> = source.entries().cloned().collect();
    let boot = entries
        .first()
        .ok_or(KernelError::Journal(JournalError::Empty))?;
    let end = entries
        .iter()
        .position(|entry| matches!(entry, Entry::End { .. }))
        .ok_or(KernelError::MissingEnd)?;
    if end != entries.len() - 1 {
        return Err(KernelError::EntriesAfterEnd);
    }
    let effects = entries[1..end].to_vec();
    let state = KernelState::boot(boot)?;
    let mut journal = Journal::new();
    journal.push(boot.clone());
    let replayed = Kernel {
        state,
        journal,
        host: Host::Replay {
            entries: effects,
            cursor: 0,
        },
    }
    .execute()?;
    compare(&source, &replayed.journal)?;
    Ok(replayed)
}

fn compare(recorded: &Journal, replayed: &Journal) -> Result<(), KernelError> {
    let recorded_lines = recorded.lines();
    let replayed_lines = replayed.lines();
    for (index, (expected, actual)) in recorded_lines.iter().zip(replayed_lines).enumerate() {
        if expected != actual {
            return Err(KernelError::Diverged {
                line: index + 1,
                expected: expected.clone(),
                actual: actual.clone(),
            });
        }
    }
    if recorded_lines.len() != replayed_lines.len() {
        return Err(KernelError::Diverged {
            line: recorded_lines.len().min(replayed_lines.len()) + 1,
            expected: format!("{} journal lines", recorded_lines.len()),
            actual: format!("{} journal lines", replayed_lines.len()),
        });
    }
    Ok(())
}

impl Kernel {
    fn execute(mut self) -> Result<Run, KernelError> {
        loop {
            if self.state.steps >= MAX_STEPS {
                return Err(KernelError::StepLimit(MAX_STEPS));
            }
            let ready: Vec<u64> = self
                .state
                .processes
                .iter()
                .filter(|(_, process)| process.status == Status::Ready)
                .map(|(id, _)| *id)
                .collect();
            if ready.is_empty() {
                break;
            }
            let mut progressed = false;
            for id in ready {
                let action = {
                    let process = self
                        .state
                        .processes
                        .get_mut(&id)
                        .expect("ready process exists");
                    agent::next_action(process)
                };
                self.state.steps += 1;
                if self.state.steps > MAX_STEPS {
                    return Err(KernelError::StepLimit(MAX_STEPS));
                }
                match action {
                    Action::Idle => {}
                    Action::Llm { prompt } => {
                        self.effect_llm(id, prompt)?;
                        progressed = true;
                    }
                    Action::Send { to, body } => {
                        self.deliver(id, &to, body)?;
                        progressed = true;
                    }
                    Action::Write { name, body } => {
                        self.state.artifacts.insert(name, body);
                        self.finish(id);
                        progressed = true;
                    }
                    Action::Done => {
                        self.finish(id);
                        progressed = true;
                    }
                }
            }
            if !progressed {
                break;
            }
        }

        let outcome = if self
            .state
            .processes
            .values()
            .all(|process| process.status == Status::Done)
        {
            Outcome::Completed
        } else {
            Outcome::Stalled
        };
        self.journal.push(Entry::End {
            outcome,
            steps: self.state.steps,
            effects: self.state.effects,
            state_hash: hash_json(&self.state),
        });

        if let Host::Replay { entries, cursor } = &self.host
            && *cursor != entries.len()
        {
            return Err(KernelError::UnusedEffects {
                recorded: entries.len(),
                used: *cursor,
            });
        }
        Ok(Run {
            state: self.state,
            journal: self.journal,
        })
    }

    fn effect_llm(&mut self, id: u64, prompt: String) -> Result<(), KernelError> {
        let seq = self.state.effects;
        let call = EffectCall::Llm {
            model: self.state.model.clone(),
            prompt,
        };
        let text = match &mut self.host {
            Host::Live(provider) => {
                let EffectCall::Llm { model, prompt } = &call;
                provider
                    .complete(&LlmRequest {
                        model: model.clone(),
                        prompt: prompt.clone(),
                    })
                    .map_err(KernelError::Provider)?
            }
            Host::Replay { entries, cursor } => {
                let entry = entries
                    .get(*cursor)
                    .ok_or(KernelError::EffectExhausted { seq })?;
                let Entry::Effect {
                    seq: found_seq,
                    call: found_call,
                    result,
                } = entry
                else {
                    return Err(KernelError::NotAnEffect { seq });
                };
                if *found_seq != seq || found_call != &call {
                    return Err(KernelError::EffectMismatch {
                        seq,
                        expected: format!("{call:?}"),
                        found: format!("{found_call:?}"),
                    });
                }
                let EffectResult::Text { text } = result;
                *cursor += 1;
                text.clone()
            }
        };
        self.journal.push(Entry::Effect {
            seq,
            call,
            result: EffectResult::Text { text: text.clone() },
        });
        self.state.effects += 1;
        self.state
            .processes
            .get_mut(&id)
            .expect("effect owner exists")
            .memory
            .insert("llm.out".to_string(), text);
        Ok(())
    }

    fn deliver(&mut self, from: u64, to: &str, body: String) -> Result<(), KernelError> {
        let target = self
            .state
            .processes
            .values()
            .find(|process| process.name == to)
            .map(|process| process.id)
            .ok_or_else(|| KernelError::MissingProcess(to.to_string()))?;
        self.state
            .processes
            .get_mut(&target)
            .expect("target process exists")
            .inbox
            .push(Message { from, body });
        Ok(())
    }

    fn finish(&mut self, id: u64) {
        self.state
            .processes
            .get_mut(&id)
            .expect("process exists")
            .status = Status::Done;
    }
}

#[derive(Debug)]
pub enum KernelError {
    Journal(JournalError),
    NotABoot,
    UnknownScenario(String),
    UnsupportedSchema {
        found: u32,
        expected: u32,
    },
    MissingEnd,
    EntriesAfterEnd,
    StepLimit(u64),
    MissingProcess(String),
    Provider(String),
    EffectExhausted {
        seq: u64,
    },
    NotAnEffect {
        seq: u64,
    },
    EffectMismatch {
        seq: u64,
        expected: String,
        found: String,
    },
    UnusedEffects {
        recorded: usize,
        used: usize,
    },
    Diverged {
        line: usize,
        expected: String,
        actual: String,
    },
}

impl fmt::Display for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KernelError::Journal(error) => write!(f, "{error}"),
            KernelError::NotABoot => write!(f, "journal does not start with a boot entry"),
            KernelError::UnknownScenario(name) => write!(f, "unknown scenario: {name}"),
            KernelError::UnsupportedSchema { found, expected } => {
                write!(
                    f,
                    "journal schema {found} is not supported (expected {expected})"
                )
            }
            KernelError::MissingEnd => write!(f, "journal has no end entry"),
            KernelError::EntriesAfterEnd => write!(f, "journal has entries after its end"),
            KernelError::StepLimit(limit) => write!(f, "step limit {limit} reached"),
            KernelError::MissingProcess(name) => write!(f, "no process named {name}"),
            KernelError::Provider(message) => write!(f, "provider failed: {message}"),
            KernelError::EffectExhausted { seq } => {
                write!(f, "journal ended before effect {seq}")
            }
            KernelError::NotAnEffect { seq } => {
                write!(f, "journal entry for effect {seq} is not an effect")
            }
            KernelError::EffectMismatch {
                seq,
                expected,
                found,
            } => {
                write!(
                    f,
                    "effect {seq} diverged\n  expected: {expected}\n  found:    {found}"
                )
            }
            KernelError::UnusedEffects { recorded, used } => {
                write!(
                    f,
                    "journal recorded {recorded} effects but the run used {used}"
                )
            }
            KernelError::Diverged {
                line,
                expected,
                actual,
            } => write!(
                f,
                "replay diverged at journal line {line}\n  recorded: {expected}\n  replayed: {actual}"
            ),
        }
    }
}

impl std::error::Error for KernelError {}
