//! The one nondeterministic boundary: model completion.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlmRequest {
    pub model: String,
    pub prompt: String,
}

/// A host that answers model calls. The kernel records every answer.
pub trait Provider {
    fn complete(&mut self, request: &LlmRequest) -> Result<String, String>;
}

/// Deterministic stand-in for a model. Used by tests and `now demo`.
pub struct CannedProvider;

impl Provider for CannedProvider {
    fn complete(&mut self, request: &LlmRequest) -> Result<String, String> {
        let task = task_of(&request.prompt);
        if request.prompt.starts_with("Plan the task") {
            Ok(format!(
                "1. read the request: {task}\n2. draft the note\n3. check the result"
            ))
        } else {
            Ok(format!(
                "Note: {task}\n\nThe plan is ready. This note was written inside the deterministic kernel."
            ))
        }
    }
}

/// Deliberately unstable host: the same prompt yields different text per call
/// and per nonce. Proves that replay, not the host, pins the outcome.
pub struct DriftProvider {
    nonce: String,
    calls: u64,
}

impl DriftProvider {
    pub fn new(nonce: impl Into<String>) -> Self {
        Self {
            nonce: nonce.into(),
            calls: 0,
        }
    }
}

impl Provider for DriftProvider {
    fn complete(&mut self, request: &LlmRequest) -> Result<String, String> {
        self.calls += 1;
        Ok(format!(
            "drift {} call {}: {}",
            self.nonce,
            self.calls,
            task_of(&request.prompt)
        ))
    }
}

fn task_of(prompt: &str) -> &str {
    prompt
        .lines()
        .find_map(|line| line.strip_prefix("TASK: "))
        .unwrap_or("the task")
}
