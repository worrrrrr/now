//! Agent process state and its transition function.
//!
//! An agent is data: a role, a goal, a queue, and ordered memory. One step
//! consults that state and returns exactly one action, so replay reruns the
//! same transition without any hidden actor.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Planner,
    Writer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Ready,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub from: u64,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Process {
    pub id: u64,
    pub name: String,
    pub role: Role,
    pub goal: String,
    pub inbox: Vec<Message>,
    pub memory: BTreeMap<String, String>,
    pub status: Status,
}

impl Process {
    pub fn new(id: u64, name: impl Into<String>, role: Role, goal: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            role,
            goal: goal.into(),
            inbox: Vec::new(),
            memory: BTreeMap::new(),
            status: Status::Ready,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Llm { prompt: String },
    Send { to: String, body: String },
    Write { name: String, body: String },
    Idle,
    Done,
}

pub fn planner_prompt(goal: &str) -> String {
    format!("Plan the task in three numbered steps.\nTASK: {goal}")
}

pub fn writer_prompt(goal: &str, plan: &str) -> String {
    format!("Write a short note from the plan.\nTASK: {goal}\nPLAN:\n{plan}")
}

/// The reducer: consume one step of process state and choose its action.
pub fn next_action(process: &mut Process) -> Action {
    match process.role {
        Role::Planner => planner_step(process),
        Role::Writer => writer_step(process),
    }
}

fn planner_step(process: &mut Process) -> Action {
    if let Some(plan) = process.memory.remove("llm.out") {
        process.memory.insert("plan".to_string(), plan.clone());
        return Action::Send {
            to: "writer".to_string(),
            body: plan,
        };
    }
    if process.memory.contains_key("plan") {
        return Action::Done;
    }
    Action::Llm {
        prompt: planner_prompt(&process.goal),
    }
}

fn writer_step(process: &mut Process) -> Action {
    if let Some(message) = process.inbox.first().cloned() {
        process.inbox.remove(0);
        process.memory.insert("plan".to_string(), message.body);
    }
    if let Some(note) = process.memory.remove("llm.out") {
        return Action::Write {
            name: "note.md".to_string(),
            body: note,
        };
    }
    if let Some(plan) = process.memory.get("plan").cloned() {
        return Action::Llm {
            prompt: writer_prompt(&process.goal, &plan),
        };
    }
    Action::Idle
}
