# now

A deterministic personal OS in Rust. Text input is normalised, matched by
deterministic detectors, routed to a tool, and answered without calling a model.
The kernel can still run LLM agents, but that is a separate path. Model calls are
journaled and replayable.

## Quick start

```text
cargo run -p now-server                       # API + built web UI on :8787
cd apps/web && bun install && bun run dev     # web UI on :5173 with API proxy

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

## Web UI

`apps/web` is the primary surface: SvelteKit 3, Tailwind CSS 4,
`@lucide/svelte` SVG icons, and `@sveltejs/adapter-static`.

- Left icon rail, conversation sidebar with amber folder icons (open folder for
  the active conversation), search, new conversation.
- Center transcript with route chips, confidence, Thai-aware composer, starter
  cards, and dedicated result cards. Exact math results are large and copyable;
  astrology answers render Sun, Moon, Ascendant, 12 positions, chart notes,
  aspects, and collapsible raw JSON.
- Right inspector with Route, Place, and Tools tabs. Place resolves offline and
  shows latitude, longitude, and timezone.
- Dark design tokens in `src/routes/layout.css`; Inter and Noto Sans Thai are
  bundled with Fontsource.
- Narrow windows show the inspector as an overlay; the folder sidebar behaves
  the same way below 900 px.

```text
cargo run -p now-server                  # serves apps/web/build and /api
cd apps/web && bun run dev               # dev server with /api proxy
cd apps/web && bun run check && bun run build
```

The Rust server is thin: it owns SQLite, geocoding, the router, and tool
execution, then returns JSON. The web app never re-implements routing and never
calls a model.

## Desktop UI

`now-desktop` remains as a native egui alternative.

- Left sidebar: conversations from SQLite, new conversation.
- Center: transcript, input, route and confidence per turn.
- Right: birthplace resolver, last route JSON, tool catalog.
- Thai text uses a bundled Noto Sans Thai font.
- State lives in `crates/desktop/src/lib.rs` and is tested headlessly. The app
  shell is `crates/desktop/src/main.rs`.

```text
cargo run -p now-desktop
```

The UI uses the same router and the same `.now/now.db` store as the CLI, so a
place or turn saved in one appears in the other. It is not a mock.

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
| `crates/db` | SQLite sessions, turns, and birthplace profile |
| `crates/cli` | `now` binary |
| `crates/desktop` | `now-desktop` egui application |
| `crates/server` | `now-server` HTTP API and static host |
| `apps/web` | SvelteKit 3 web UI |

Dependency direction is one way. Detectors live in their domain crates and
implement a trait from `context`. `command` owns tools and depends on calc and
astro. `agent` composes detectors, router, geo, and registry. `cli` and
`desktop` add persistence and presentation.

## Sessions and storage

`now ask` stores each turn in `.now/now.db` unless `--no-db` is passed.

```text
now ask "solve x^2 - 1 = 0" --session work
now ask "2 + 2" --session work
now history --session work
```

Tables are STRICT and WAL: `sessions`, `turns`, `profiles`. The database stores
raw input, route JSON, answer, and sequence. The router stays pure.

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

## Verify

```text
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -- --ignored   # live Ollama replay, needs ollama serve
```

## Deliberately absent

- No LLM in the routing path. A semantic or LLM fallback would be an explicit
  later tier, never the default.
- No online geocoding. The gazetteer is the fixed 34,267-place GeoNames dump
  (population above 15,000 or capitals), not every village.
- No authentication. The server binds to 127.0.0.1 for a single local user.
- No preemption or parallel threads in the kernel.
- No capability model yet; the effect boundary is where it goes.
- No multivariate CAS, complex numbers, or solver for systems.
- No JPL data files wired in; the analytic engine is the default.
