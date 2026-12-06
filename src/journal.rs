//! Append-only, hash-chained run journal.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::hash::sha256_hex;

pub const SCHEMA: u32 = 1;
const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EffectCall {
    Llm { model: String, prompt: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EffectResult {
    Text { text: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Completed,
    Stalled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Entry {
    Boot {
        schema: u32,
        scenario: String,
        goal: String,
        model: String,
    },
    Effect {
        seq: u64,
        call: EffectCall,
        result: EffectResult,
    },
    End {
        outcome: Outcome,
        steps: u64,
        effects: u64,
        state_hash: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Record {
    prev: String,
    entry: Entry,
}

#[derive(Debug, Clone)]
pub struct Journal {
    prev: String,
    records: Vec<Record>,
    lines: Vec<String>,
}

impl Journal {
    pub fn new() -> Self {
        Self {
            prev: GENESIS.to_string(),
            records: Vec::new(),
            lines: Vec::new(),
        }
    }

    pub fn push(&mut self, entry: Entry) {
        let record = Record {
            prev: self.prev.clone(),
            entry,
        };
        let line = serde_json::to_string(&record).expect("journal entries are serializable");
        self.prev = sha256_hex(line.as_bytes());
        self.lines.push(line);
        self.records.push(record);
    }

    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.records.iter().map(|record| &record.entry)
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn head(&self) -> &str {
        &self.prev
    }

    pub fn render(&self) -> String {
        let mut out = self.lines.join("\n");
        out.push('\n');
        out
    }

    pub fn parse(text: &str) -> Result<Self, JournalError> {
        let mut journal = Journal::new();
        for (index, line) in text.lines().enumerate() {
            if line.is_empty() {
                continue;
            }
            journal.append_line(index + 1, line)?;
        }
        if journal.records.is_empty() {
            return Err(JournalError::Empty);
        }
        Ok(journal)
    }

    fn append_line(&mut self, number: usize, line: &str) -> Result<(), JournalError> {
        let record: Record =
            serde_json::from_str(line).map_err(|source| JournalError::Malformed {
                line: number,
                source: source.to_string(),
            })?;
        if record.prev != self.prev {
            return Err(JournalError::Chain { line: number });
        }
        self.prev = sha256_hex(line.as_bytes());
        self.records.push(record);
        self.lines.push(line.to_string());
        Ok(())
    }
}

impl Default for Journal {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug)]
pub enum JournalError {
    Empty,
    Malformed { line: usize, source: String },
    Chain { line: usize },
}

impl fmt::Display for JournalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JournalError::Empty => write!(f, "journal is empty"),
            JournalError::Malformed { line, source } => {
                write!(f, "journal line {line} is not valid json: {source}")
            }
            JournalError::Chain { line } => {
                write!(f, "journal line {line} breaks the hash chain")
            }
        }
    }
}

impl std::error::Error for JournalError {}
