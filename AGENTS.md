# Agent notes

## Commands

```text
cargo build
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt
cargo run -p now-cli -- ask "แก้สมการ x^2 - 5*x + 6 = 0"
cargo run -p now-server
cd apps/web && bun run check && bun run build
cd apps/web && bun run dev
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
- `crates/geo` is offline only. The GeoNames dataset is compiled in. Refresh it
  only with `scripts/fetch-geo-data.ps1`, never at runtime. Do not add API keys or
  network lookups to the geo path.
- `crates/desktop` state must stay testable without a window. UI code reads
  `AppState`; it does not call tools or SQLite directly.
- The desktop app must keep the bundled Noto Sans Thai font so Thai input and
  output render on every platform.

- `apps/web` is presentation only. It calls `/api`; it must not duplicate the
  router, detectors, or tool execution in TypeScript.
- `crates/server` is a thin host adapter: parse request, call `now-agent`,
  `now-db`, or `now-geo`, return JSON. No routing logic lives there.
- Web tool types mirror the server response. Update both sides in the same
  change when the API shape moves.
- Keep Lucide SVG icons for controls and amber folder icons for conversations.
  Every new control needs a real action, not a decorative icon.
- Design tokens live in `apps/web/src/routes/layout.css`. Do not scatter raw
  hex colors through components.

- A clear expression or slash command must resolve to `Execution::Direct` and return
  the tool output verbatim. Never feed a direct tool result through an agent or
  model that could rewrite it.
- Non-polynomial equations fall back to the labelled numeric search. Keep the
  `numeric roots` and residual text; do not present it as an exact solution.
