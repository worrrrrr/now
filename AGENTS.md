# Agent notes

## Commands

```text
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt
cargo run -- demo
cargo run -- calc "2^100"
cargo run -- astro bazi --date 1992-08-08 --time 16:49 --tz Asia/Bangkok --lat 16.05 --lon 101.28
```

## Rules

- Kernel modules (`agent`, `effect`, `hash`, `journal`, `kernel`, `scenario`)
  must not read wall time, entropy, environment variables, files, or the
  network. `src/lib.rs` enforces this with a source test.
- Hashed state uses `BTreeMap` and `Vec` only. No `HashMap` or `HashSet`.
- Any change to prompts, state shape, or journal entries changes state hashes.
  Bump `journal::SCHEMA` when recorded journals from earlier builds must be
  rejected, and update the golden hash test.
- Journals are read-only artifacts. Never edit one to make a test pass.
- Host adapters (`src/ollama.rs`, `src/main.rs`, `src/store.rs`) are the only
  place for time, environment, network, and file I/O.
- `crates/calc` must stay pure: no time, no environment, no I/O. All numeric
  input crosses the CLI boundary and is parsed into typed values there.
- `crates/astro` must stay pure and offline. The analytic ephemeris is the
  reference engine; do not add network calls or per-run randomness.
- A symbolic result must be exact or an explicit error. Never substitute a
  floating-point approximation for exact algebra.
