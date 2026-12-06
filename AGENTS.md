# Agent notes

## Commands

```text
cargo build
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt
cargo run -p now-cli -- ask "แก้สมการ x^2 - 5*x + 6 = 0"
cargo run -p now-cli -- demo
```

## Rules

- Kernel modules (`agent`, `effect`, `hash`, `journal`, `kernel`, `scenario`)
  must not read wall time, entropy, environment variables, files, or the
  network. `src/lib.rs` enforces this with a source test.
- Hashed state uses `BTreeMap` and `Vec` only. No `HashMap` or `HashSet`.
- Any change to prompts, state shape, or journal entries changes state hashes.
  Bump `journal::SCHEMA` when old journals must be rejected, and update the
  golden hash test.
- Journals are read-only artifacts. Never edit one to make a test pass.
- Host adapters (`src/ollama.rs`, `src/store.rs`, `crates/db`, `crates/cli`) are
  the only place for time, environment, network, and file I/O.
- `crates/agent`, `crates/command`, `crates/context`, and detectors must not
  call an LLM. The routing path is deterministic.
- Detectors live in their domain crate and implement `now_context::Detector`.
  The router does not parse user text.
- Tool execution validates typed args at the registry boundary. A tool never
  receives raw user text.
- `crates/calc` must stay pure: no time, no environment, no I/O. All numeric
  input crosses the CLI boundary and is parsed into typed values there.
- `crates/astro` must stay pure and offline. The analytic ephemeris is the
  reference engine; do not add network calls or per-run randomness.
- A symbolic result must be exact or an explicit error. Never substitute a
  floating-point approximation for exact algebra.
- `crates/geo` is offline only. Do not add network lookups, API keys, or
  per-run data downloads. The city and timezone data are compiled in.
- `crates/desktop` state must stay testable without a window. UI code reads
  `AppState`; it does not call tools or SQLite directly.
- The desktop app must keep the bundled Noto Sans Thai font so Thai input and
  output render on every platform.
