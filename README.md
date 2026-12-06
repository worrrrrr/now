# now

A deterministic agent kernel in Rust, with exact math and four astrology engines.

The kernel schedules agents as processes, journals every nondeterministic call,
and replays any run to the same state and the same journal bytes. The two tool
crates are deterministic by construction: `calc` computes exact rational and
symbolic results, `astro` computes charts from an analytic ephemeris.

## Quick start

```text
cargo run -- demo
cargo run -- run
cargo run -- replay .now/runs/<hash>.jsonl
cargo run -- calc "2^100"
cargo run -- calc factor "x^3 - 6*x^2 + 11*x - 6"
cargo run -- calc solve "x^2 - 5*x + 6 = 0"
cargo run -- astro western --date 1992-08-08 --time 16:49 --tz Asia/Bangkok --lat 16.05 --lon 101.28
cargo run -- astro bazi    --date 1992-08-08 --time 16:49 --tz Asia/Bangkok --lat 16.05 --lon 101.28
```

`now demo` runs one scenario against two drifting hosts. The live states differ,
then both journals replay byte for byte. `now run` executes, replays in-process,
and saves the journal. `--provider ollama` sends model calls to a local Ollama.

## Determinism

- No ambient inputs in the kernel: no wall clock, entropy, environment, files,
  or network. A source test fails if the core files use them.
- Hashed state uses `BTreeMap` and `Vec` only. Iteration order cannot wobble.
- Every nondeterministic host call is an effect. Live runs record the result;
  replay reads it, checks that the call matches, and compares the finished
  journal line by line.
- Journals are hash-chained and versioned (`SCHEMA`). Tampering breaks the
  chain. A changed prompt fails replay at the effect that no longer matches.
- Given a journal, replay either reproduces the run exactly or fails with the
  first line that diverged.

Journal shape, one JSON object per line:

```json
{"prev":"0000...","entry":{"type":"boot","schema":1,"scenario":"brief","goal":"...","model":"lfm3:1.7b"}}
{"prev":"<hash>","entry":{"type":"effect","seq":0,"call":{"type":"llm","model":"lfm3:1.7b","prompt":"..."},"result":{"type":"text","text":"..."}}}
{"prev":"<hash>","entry":{"type":"end","outcome":"completed","steps":6,"effects":2,"state_hash":"..."}}
```

## Workspace

| Path | Role |
|---|---|
| `src/` | kernel, journal, replay, CLI |
| `crates/calc` | exact decimal calculator, symbolic algebra, number theory |
| `crates/astro` | Western, Vedic, BaZi, and Human Design charts |

### calc

Exact arithmetic uses `rust_decimal` for decimal input and `BigRational` for
symbolic work. Supported:

- exact rationals and arbitrary-size integers (`2^100`, `100!`, `binomial(100,50)`)
- simplify, expand, collect like terms, rational powers, radical simplification
- polynomial expand and factor in one variable, including rational roots and
  difference of squares
- exact real solutions for linear and quadratic equations; rational roots for
  higher degrees, with a partial-result marker when a factor stays above degree 2
- exact symbolic differentiation (powers, products, sums, `sin`, `cos`, `tan`,
  `ln`, `exp`, `sqrt`)
- number theory: factorisation, primality, divisors, totient, modular powers,
  modular inverse, gcd, lcm, factorials, binomials
- the original decimal engine: variables, `ans`, percent semantics, financial
  helpers, numeric root search with residuals (`now_calc::solve`)

Not a full SymPy: no multivariate factoring, systems of equations, complex
roots, transcendental solving, or trig identities. The symbolic engine reports
an error rather than guessing outside its supported forms.

### astro

`astro-calc-core` analytic series (VSOP87 for the Sun and planets, ELP/MPP02
for the Moon), no data files, no network, no C library.

- **Western**: tropical positions, Placidus or 11 other house systems, aspects,
  dignities, lunar phase, chart patterns, optional fixed stars.
- **Vedic**: Lahiri or 16 other ayanamshas, whole-sign houses, nakshatra and
  pada, panchanga (tithi, karana, yoga, vara), Vimshottari dasha with two levels
  of subperiods, navamsa, gochara transits from the natal Moon.
- **BaZi**: year, month, day, hour pillars, solar-term month index, hidden
  stems, ten gods, five-element counts, branch clashes/harmonies/trines, useful
  god heuristic, luck pillars, annual pillars, optional true solar time.
- **Human Design**: 26 activations (13 personality, 13 design), gate/line/color/
  tone/base from the Rave Mandala, channels, defined centers, type, authority,
  strategy, profile, definition, incarnation cross.

Accuracy: the analytic engine is about 0.1 degrees for the Sun and Moon and
0.2 to 2.5 degrees for the planets inside 1850 to 2150. Pluto uses a separate
fallback. A birth within a few hours of a solar term can therefore change the
BaZi month pillar. For arcsecond work, open JPL files instead of the analytic
fallback.

## Verify

```text
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test -- --ignored   # live Ollama replay, needs ollama serve
```

The test suite covers journal replay, tamper detection, schema rejection,
golden state hashes, exact algebra, number theory, reference charts for all four
astrology systems, and CLI end-to-end calls.

## Deliberately absent

- No preemption, priorities, or parallel threads. One step at a time is the point.
- No capability or permission model yet. The effect boundary is where it goes.
- No persistence beyond the journal, no checkpointing, no multi-node runs.
- No multivariate CAS, no complex numbers, no systems solver.
- No JPL ephemeris files wired in yet; the analytic engine is the default.
