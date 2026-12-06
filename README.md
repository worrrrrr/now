# now

A deterministic personal OS in Rust. Text input is normalised, matched by
deterministic detectors, routed to a tool, and answered without calling a model.
The kernel can still run LLM agents, but that is a separate path. Model calls are
journaled and replayable.

## Quick start

```text
cargo run -p now-cli -- ask "แก้สมการ x^2 - 5*x + 6 = 0"
cargo run -p now-cli -- ask "ดูดวง 1992-08-08 16:49" --place Bangkok
cargo run -p now-cli -- ask "ดูดวงที่เชียงใหม่ 1992-08-08 16:49"
cargo run -p now-cli -- place set "Chiang Mai" --session me
cargo run -p now-cli -- ask "ดูดวง 1992-08-08 16:49" --session me
cargo run -p now-cli -- tools
cargo run -p now-desktop
```

The math calls never touch a model. Astrology resolves the birthplace offline,
then runs the chart engine.

## Zero-token pipeline

```text
raw text
  -> context::normalise        NFC, trim, collapse spaces, keep the raw string
  -> slash command?            /calc, /astro execute directly (tier 0)
  -> detectors                 calc and astro inspect keywords and patterns (tier 1)
  -> router                    highest confidence, integer scores, margin check
  -> place resolution          offline city -> lat/lon/timezone when astro needs it
  -> tool registry             typed args, pure execution
  -> answer                    text or JSON
```

Rules:

- A clear slash command or expression executes its tool directly. The route is
  marked `execution: "direct"`, the tool output is returned verbatim, and no
  agent or model sees it. This covers `9.8 - 9.11`, `3^x = x^9`, and
  `/calc ...`.
- The router never calls a model. If nothing is confident, it clarifies.
- Two candidates within 10 confidence points clarify instead of guessing.
- Astro needs date, time, and a birthplace. Missing fields come back as a typed
  list, never a fabricated chart.
- Slash commands bypass detection entirely.
- Session context carries `last_domain` and a saved birthplace.

Examples that route deterministically:

| Input | Route |
|---|---|
| `2 + 2` | `calc.simplify` |
| `9.8 - 9.11` | `calc.eval` -> `0.69` |
| `แก้สมการ x^2 - 5*x + 6 = 0` | `calc.solve` -> `2, 3` |
| `แยกตัวประกอบ x^3 - 6*x^2 + 11*x - 6` | `calc.factor` |
| `factorint 360` | `calc.factorint` -> `2^3 * 3^2 * 5` |
| `ดูดวง 1992-08-08 16:49 --place Bangkok` | `astro.western` |
| `ดูดวงที่เชียงใหม่ 1992-08-08 16:49` | `astro.western` + Chiang Mai |
| `ba zi 1992-08-08 16:49` | `astro.bazi` |
| `/astro hd --date ... --time ... --tz ... --lat ... --lon ...` | `astro.hd` |

## Geo

`crates/geo` bundles the GeoNames `cities15000` dump: 34,267 places with
latitude, longitude, country, population, IANA timezone, and alternate names.
The compressed dataset is compiled in. `tzf-rs` supplies coordinates-only
timezone lookups. No HTTP, no API key, no model, and no hand-maintained city list.

- Exact names, `City, Country`, and alternate names from GeoNames. Thai names
  such as กรุงเทพ and เชียงใหม่ come from the data, not a hardcoded alias table.
- Free text is scanned for Thai aliases and English place phrases such as
  `born in Bangkok`.
- Ambiguous names return a candidate list instead of a guess.
- The resolved place is saved per session, so later charts need only the date
  and time.

```text
now place                 # show the session birthplace
now place set "Yala"      # resolve and save
now ask "ดูดวง 1992-08-08 16:49" --session default
```

## Projects, agents, chats

- A **project** scopes its agents and chats. The database seeds a `now` project.
- An **agent** has a name, instructions, model label, and a tool allowlist. The
  seeded `Direct` agent allows all tools.
- A **chat** belongs to one project and one agent. Its turns are the transcript.
- The desktop sidebar has project and agent pickers, a new-chat button, and the
  chats for the selected project. Projects, agents, and chats can be created,
  edited, and deleted. The last project and the last agent are protected, and
  every delete asks for confirmation.
- The inspector edits the current agent's instructions and allowed tools. A tool
  outside the allowlist fails with a deterministic error instead of running.
- Agent instructions and model are stored now. An LLM agent loop is not wired
  yet; the current runtime is the deterministic direct router.

## Desktop UI

`now-desktop` is the native egui application. All icons are Lucide SVGs; the
conversation folder uses the Material Icon Theme SVG.

- Left sidebar: wordmark, new session, Agents / Tools / Places, and the
  workspace tree. The selected workspace expands to its chats; each row is
  clickable and named for screen readers.
- Header: chat title, direct-mode badge, Chat / Trajectory tabs, workspace
  settings, inspector toggle.
- Center: transcript with right-aligned user bubbles, the direct tool row,
  verbatim output, and a collapsible route detail. A turn rail on the right
  jumps to any turn.
- Composer: slash and @ tokens render as chips with a remove button, a slash
  menu inserts real command templates, `+` offers the same commands, the agent
  picker switches agents, and Enter sends while Shift+Enter adds a line.
- Trajectory: filter chips, search, a per-turn lane strip, and log rows with
  domain badges. Clicking a lane bar opens that turn in Chat and scrolls to it.
- Right dock: agent editor, last route JSON, offline birthplace resolver, and
  the tool catalog.
- Thai text uses a bundled Noto Sans Thai font. The window icon is a PNG, and
  the executable icon and version metadata come from `build.rs` / `winres`.
- UI code lives in `crates/desktop/src/app` and is part of the library, so the
  whole shell can be driven without a window. `crates/desktop/src/main.rs` only
  calls `app::run`.

```text
cargo run -p now-desktop
```

The UI uses the same router and the same per-user SQLite store as the CLI, so a
place or turn saved in one appears in the other. It is not a mock.

### Headless UI tests

`egui_kittest` drives the real widgets through AccessKit. No window, no
SendKeys, no screenshot diff:

```text
cargo test -p now-desktop --test ui
```

The tests cover creating a chat, sending a direct expression, chip removal,
slash templates, Enter vs Shift+Enter, tab switching, both delete
confirmations, the last-project guard, and inspector navigation. The harness
fails on any interactive widget without an accessible name.

A wgpu renderer is also available for inspection without a desktop window:

```text
cargo test -p now-desktop --test ui headless_screenshots -- --ignored
```

It writes `.artifacts/headless-*.png` for the empty state, slash menu, chips,
chat, and trajectory.

## Workspace

| Path | Role |
|---|---|
| `src/` | deterministic kernel: scheduler, journal, replay |
| `crates/context` | input normalisation, `Domain`, `Detector` contract |
| `crates/geo` | offline GeoNames gazetteer and timezone lookup |
| `crates/calc` | detector, exact decimal engine, symbolic algebra, number theory |
| `crates/astro` | detector, Western, Vedic, BaZi, Human Design charts |
| `crates/command` | tool registry, typed execution, slash parser |
| `crates/agent` | zero-token router: normalise, detect, validate, execute |
| `crates/db` | SQLite projects, agents, chats, turns, and birthplace profile |
| `crates/cli` | `now` binary |
| `crates/desktop` | `now-desktop` egui application |

Dependency direction is one way. Detectors live in their domain crates and
implement a trait from `context`. `command` owns tools and depends on calc and
astro. `agent` composes detectors, router, geo, and registry. `cli` and
`desktop` add persistence and presentation.

## Sessions and storage

`now ask` stores each turn unless `--no-db` is passed. The default database is
`%LOCALAPPDATA%\now\now.db` on Windows and
`$XDG_DATA_HOME/now/now.db` (or `~/.local/share/now/now.db`) elsewhere.
`NOW_DB` overrides it next to every command that has no `--db` flag. On the first
run, a legacy workspace `.now/now.db` is copied to the per-user path.

```text
now ask "solve x^2 - 1 = 0" --session work
now ask "2 + 2" --session work
now history --session work
```

Tables are STRICT and WAL: `projects`, `agents`, `sessions` (chats), `turns`,
and `profiles`. Each chat records its project and agent. The database stores raw
input, route JSON, answer, sequence, and the agent allowlist. The schema has a
`PRAGMA user_version` guard and rejects a database written by a newer build.
`now backup <path>` writes a consistent `VACUUM INTO` copy.

## Kernel determinism

The kernel path (`now run`, `now demo`, `now replay`) schedules agents, records
every nondeterministic call in a hash-chained journal, and replays a run to the
same state and journal bytes. Core modules never read time, entropy, env, files,
or network; a source test enforces it. Hashed state uses `BTreeMap` and `Vec`
only.

## calc

Exact arithmetic uses `rust_decimal` for decimal input and `BigRational` for
symbolic work.

- rationals, arbitrary-size integers, `2^100`, `100!`, `binomial(100,50)`
- simplify, expand, collect like terms, rational powers, radical simplification
- polynomial expand and factor in one variable, rational roots, difference of squares
- exact real roots for linear and quadratic equations; rational roots above that
- non-polynomial equations such as `3^x = x^9` fall back to a labelled numeric
  search over `[-100, 100]`, with residuals; the output is never rewritten by an
  agent
- symbolic derivative of powers, products, sums, `sin`, `cos`, `tan`, `ln`,
  `exp`, `sqrt`
- factorint, primality, divisors, totient, modpow, modinverse, gcd, lcm

Not a full SymPy: no multivariate factoring, systems, complex roots,
transcendental solving, or trig identities. It errors rather than guessing.

## astro

`astro-calc-core` analytic series (VSOP87 and ELP/MPP02), no data files, no
network, no C library.

- **Western**: tropical positions, Placidus or 11 other house systems, aspects,
  dignities, lunar phase, chart patterns, optional fixed stars.
- **Vedic**: Lahiri or 16 other ayanamshas, whole-sign houses, nakshatra and pada,
  panchanga, Vimshottari dasha with two subperiod levels, navamsa, gochara.
- **BaZi**: four pillars, solar-term month, hidden stems, ten gods, elements,
  branch interactions, useful-god heuristic, luck pillars, annual pillars.
- **Human Design**: 26 activations, gate/line/color/tone/base, channels, centers,
  type, authority, strategy, profile, definition, incarnation cross.

Accuracy: about 0.1 degrees for the Sun and Moon and 0.2 to 2.5 degrees for the
planets inside 1850 to 2150. Pluto uses a fallback. A birth within a few hours of
a solar term can change the BaZi month pillar.

## Install and release

Build the Windows package:

```text
powershell -ExecutionPolicy Bypass -File scripts/build-release.ps1
```

The script writes `dist/now-<version>-windows-x64.zip` with `now.exe`,
`now-desktop.exe`, the README, and the license. `now version` prints the build
version. The desktop window title, app icon, and footer carry the same version.

Data is per user, not per working directory. Back up before upgrading:

```text
now backup C:\Users\me\now-backup.db
```

## Verify

```text
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p now-desktop --test ui  # headless egui shell
cargo build --release -p now-cli -p now-desktop
cargo test -- --ignored   # live Ollama replay, needs ollama serve
```

## Deliberately absent

- No LLM in the routing path. A semantic or LLM fallback would be an explicit
  later tier, never the default.
- No LLM agent loop yet. Agent identity, instructions, and tool allowlists are
  real; the runtime still executes deterministic routes only.
- No online geocoding. The gazetteer is the fixed 34,267-place GeoNames dump
  (population above 15,000 or capitals), not every village.
- No preemption or parallel threads in the kernel.
- No capability model yet; the effect boundary is where it goes.
- No multivariate CAS, complex numbers, or solver for systems.
- No JPL data files wired in; the analytic engine is the default.
