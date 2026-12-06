# now

A deterministic agent kernel in Rust, a zero-token router, exact math, and four
astrology engines.

Text input is normalised, matched by deterministic detectors, routed to a tool,
and answered without calling a model. The kernel can still run LLM agents, but
that is a separate path. Model calls are journaled and replayable.

## Quick start

```text
cargo run -p now-cli -- ask "แก้สมการ x^2 - 5*x + 6 = 0"
cargo run -p now-cli -- ask "แยกตัวประกอบ x^3 - 6*x^2 + 11*x - 6"
cargo run -p now-cli -- ask "9.8 - 9.11"
cargo run -p now-cli -- ask "ดูดวง 1992-08-08 16:49" --tz Asia/Bangkok --lat 16.05 --lon 101.28
cargo run -p now-cli -- route "1992-08-08 16:49"
cargo run -p now-cli -- tools
cargo run -p now-cli -- demo
```

The first three never touch a model. The astrology call runs the chart engine
and prints its JSON.

## Zero-token pipeline

```text
raw text
  -> context::normalise        NFC, trim, collapse spaces, keep the raw string
  -> slash command?            /calc, /astro execute directly (tier 0)
  -> detectors                 calc and astro inspect keywords and patterns (tier 1)
  -> router                    highest confidence, integer scores, margin check
  -> tool registry             typed args, pure execution
  -> answer                    text or JSON
```

Rules:

- The router never calls a model. If nothing is confident, it clarifies.
- Two candidates within 10 confidence points clarify instead of guessing.
- A detector that needs birth data but gets none returns a typed list of missing
  fields, not a fabricated chart.
- Slash commands bypass detection entirely.
- Session context carries `last_domain` so a follow-up can stay in the same
  domain. The original input is kept verbatim.

Examples that route deterministically:

| Input | Route |
|---|---|
| `2 + 2` | `calc.simplify` |
| `9.8 - 9.11` | `calc.eval` → `0.69` |
| `แก้สมการ x^2 - 5*x + 6 = 0` | `calc.solve` → `2, 3` |
| `แยกตัวประกอบ x^3 - 6*x^2 + 11*x - 6` | `calc.factor` |
| `factorint 360` | `calc.factorint` → `2^3 * 3^2 * 5` |
| `ดูดวง 1992-08-08 16:49` | `astro.western` |
| `ba zi 1992-08-08 16:49` | `astro.bazi` |
| `/astro hd --date ... --time ... --tz ... --lat ... --lon ...` | `astro.hd` |

## Workspace

| Path | Role |
|---|---|
| `src/` | deterministic kernel: scheduler, journal, replay |
| `crates/context` | input normalisation, `Domain`, `Detector` contract, text helpers |
| `crates/calc` | detector, exact decimal engine, symbolic algebra, number theory |
| `crates/astro` | detector, Western, Vedic, BaZi, Human Design charts |
| `crates/command` | tool registry, typed execution, slash parser |
| `crates/agent` | zero-token router: normalise, detect, validate, execute |
| `crates/db` | SQLite sessions and turns for context and history |
| `crates/cli` | `now` binary |

Dependency direction is one way. Detectors live in their domain crates and
implement a trait from `context`. `command` owns tools and depends on calc and
astro. `agent` composes detectors, router, and registry. `cli` adds persistence
and the kernel commands. No crate above `context` reads user text twice.

## Sessions

`now ask` stores each turn in `.now/now.db` unless `--no-db` is passed.

```text
now ask "solve x^2 - 1 = 0" --session work
now ask "2 + 2" --session work
now history --session work
```

The database is a host adapter. It stores the raw input, the route as JSON, the
answer, and a sequence number. The core router stays pure and can run from any
client.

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
- No preemption or parallel threads in the kernel.
- No capability model yet; the effect boundary is where it goes.
- No multivariate CAS, complex numbers, or solver for systems.
- No JPL data files wired in; the analytic engine is the default.
