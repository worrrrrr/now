#![forbid(unsafe_code)]
//! now: a deterministic agent kernel.
//!
//! The kernel owns agent state, a deterministic round-robin scheduler, and an
//! append-only journal. Nondeterministic host calls (model completions) enter
//! through one effect boundary; their results are recorded and replayed.
//!
//! Determinism contract:
//! - core modules never read wall time, entropy, environment, network, or files
//! - every collection in hashed state is ordered (`BTreeMap`, `Vec`)
//! - the journal is a hash-chained, versioned contract
//! - replay produces the same journal bytes as the recorded run, or fails

pub mod agent;
pub mod effect;
pub mod hash;
pub mod journal;
pub mod kernel;
pub mod ollama;
pub mod scenario;
pub mod store;

pub use kernel::{KernelError, Run, replay, run};
pub use scenario::Scenario;

#[cfg(test)]
mod guard {
    #[test]
    fn core_never_reads_ambient_state() {
        let banned = [
            "SystemTime",
            "Instant",
            "HashMap",
            "HashSet",
            "rand::",
            "thread::spawn",
            "std::env",
            "std::fs",
        ];
        for (name, source) in [
            ("agent.rs", include_str!("agent.rs")),
            ("effect.rs", include_str!("effect.rs")),
            ("hash.rs", include_str!("hash.rs")),
            ("journal.rs", include_str!("journal.rs")),
            ("kernel.rs", include_str!("kernel.rs")),
            ("scenario.rs", include_str!("scenario.rs")),
        ] {
            for token in banned {
                assert!(
                    !source.contains(token),
                    "{name} must not use {token}: core state has to stay deterministic"
                );
            }
        }
    }
}
