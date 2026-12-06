//! Tool registry and slash command parser. Tools are pure; execution is
//! deterministic and never calls a model.

use std::collections::BTreeMap;
use std::fmt;

use chrono::{NaiveDate, NaiveTime};
use now_astro::{BirthData, ChartRequest, Track};
use now_calc::symbolic::{self, SolveOutcome};
use now_calc::{evaluate, number};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolOutput {
    pub text: String,
    pub json: Option<serde_json::Value>,
}

impl ToolOutput {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            json: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolError {
    message: String,
}

impl ToolError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ToolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ToolError {}

pub trait Tool {
    fn name(&self) -> &'static str;
    fn summary(&self) -> &'static str;
    fn run(&self, args: &BTreeMap<String, String>) -> Result<ToolOutput, ToolError>;
}

#[derive(Default)]
pub struct Registry {
    tools: BTreeMap<&'static str, Box<dyn Tool>>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn builtin() -> Self {
        let mut registry = Self::new();
        for kind in CalcKind::ALL {
            registry.register(CalcTool { kind });
        }
        for track in [
            Track::Western,
            Track::Vedic,
            Track::Bazi,
            Track::HumanDesign,
        ] {
            registry.register(AstroTool { track });
        }
        registry
    }

    pub fn register<T: Tool + 'static>(&mut self, tool: T) {
        self.tools.insert(tool.name(), Box::new(tool));
    }

    pub fn run(
        &self,
        name: &str,
        args: &BTreeMap<String, String>,
    ) -> Result<ToolOutput, ToolError> {
        let tool = self
            .tools
            .get(name)
            .ok_or_else(|| ToolError::new(format!("unknown tool '{name}'")))?;
        tool.run(args)
    }

    pub fn list(&self) -> Vec<(&'static str, &'static str)> {
        self.tools
            .iter()
            .map(|(name, tool)| (*name, tool.summary()))
            .collect()
    }

    pub fn has(&self, name: &str) -> bool {
        self.tools.contains_key(name)
    }
}

#[derive(Debug, Clone, Copy)]
struct CalcTool {
    kind: CalcKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CalcKind {
    Eval,
    Simplify,
    Expand,
    Factor,
    Solve,
    Diff,
    FactorInt,
    ModPow,
    Binomial,
    Factorial,
    Totient,
    Divisors,
}

impl CalcKind {
    const ALL: [Self; 12] = [
        Self::Eval,
        Self::Simplify,
        Self::Expand,
        Self::Factor,
        Self::Solve,
        Self::Diff,
        Self::FactorInt,
        Self::ModPow,
        Self::Binomial,
        Self::Factorial,
        Self::Totient,
        Self::Divisors,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Eval => "calc.eval",
            Self::Simplify => "calc.simplify",
            Self::Expand => "calc.expand",
            Self::Factor => "calc.factor",
            Self::Solve => "calc.solve",
            Self::Diff => "calc.diff",
            Self::FactorInt => "calc.factorint",
            Self::ModPow => "calc.modpow",
            Self::Binomial => "calc.binomial",
            Self::Factorial => "calc.factorial",
            Self::Totient => "calc.totient",
            Self::Divisors => "calc.divisors",
        }
    }

    fn summary(self) -> &'static str {
        match self {
            Self::Eval => "exact decimal evaluation",
            Self::Simplify => "simplify an exact symbolic expression",
            Self::Expand => "expand a product of sums",
            Self::Factor => "factor a one-variable polynomial",
            Self::Solve => "solve an equation for real roots",
            Self::Diff => "symbolic derivative",
            Self::FactorInt => "prime factorisation of an integer",
            Self::ModPow => "modular power",
            Self::Binomial => "binomial coefficient",
            Self::Factorial => "factorial",
            Self::Totient => "Euler totient",
            Self::Divisors => "all divisors",
        }
    }
}

impl Tool for CalcTool {
    fn name(&self) -> &'static str {
        self.kind.name()
    }

    fn summary(&self) -> &'static str {
        self.kind.summary()
    }

    fn run(&self, args: &BTreeMap<String, String>) -> Result<ToolOutput, ToolError> {
        let output = match self.kind {
            CalcKind::Eval => {
                let value = evaluate(required(args, "expr")?)
                    .map_err(|error| ToolError::new(error.to_string()))?;
                value.display
            }
            CalcKind::Simplify => symbolic::simplify_text(required(args, "expr")?)
                .map_err(|error| ToolError::new(error.to_string()))?,
            CalcKind::Expand => symbolic::expand_text(required(args, "expr")?)
                .map_err(|error| ToolError::new(error.to_string()))?,
            CalcKind::Factor => symbolic::factor_text(
                required(args, "expr")?,
                optional(args, "var").unwrap_or("x"),
            )
            .map_err(|error| ToolError::new(error.to_string()))?,
            CalcKind::Solve => {
                let expression = required(args, "expr")?;
                let variable = optional(args, "var").unwrap_or("x");
                match symbolic::solve(expression, variable) {
                    Ok(outcome) => render_solve(outcome),
                    Err(error) if error.kind() == now_calc::CalcErrorKind::UnsupportedOperation => {
                        let solutions =
                            now_calc::solve(expression, variable, -100.0, 100.0, 20_000)
                                .map_err(|error| ToolError::new(error.to_string()))?;
                        render_numeric_solve(&solutions)
                    }
                    Err(error) => return Err(ToolError::new(error.to_string())),
                }
            }
            CalcKind::Diff => symbolic::diff_text(
                required(args, "expr")?,
                optional(args, "var").unwrap_or("x"),
            )
            .map_err(|error| ToolError::new(error.to_string()))?,
            CalcKind::FactorInt => {
                let value = number::parse_int(required(args, "n")?)
                    .map_err(|error| ToolError::new(error.to_string()))?;
                let negative = value < num_bigint::BigInt::from(0);
                format!(
                    "{}{}",
                    if negative { "-1 * " } else { "" },
                    number::render_factors(&number::factor_integer(&value))
                )
            }
            CalcKind::ModPow => {
                let base = parse_bigint(required(args, "base")?)?;
                let exponent = parse_bigint(required(args, "exp")?)?;
                let modulus = parse_bigint(required(args, "mod")?)?;
                number::mod_pow(&base, &exponent, &modulus)
                    .map_err(|error| ToolError::new(error.to_string()))?
                    .to_string()
            }
            CalcKind::Binomial => {
                let n = parse_u32(required(args, "n")?)?;
                let k = parse_u32(required(args, "k")?)?;
                number::binomial(n, k).to_string()
            }
            CalcKind::Factorial => {
                let n = parse_u32(required(args, "n")?)?;
                number::factorial(n).to_string()
            }
            CalcKind::Totient => {
                let n = parse_bigint(required(args, "n")?)?;
                number::totient(&n).to_string()
            }
            CalcKind::Divisors => {
                let n = parse_bigint(required(args, "n")?)?;
                number::divisors(&n)
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        };
        Ok(ToolOutput::text(output))
    }
}

fn render_numeric_solve(solutions: &now_calc::Solutions) -> String {
    if solutions.roots.is_empty() {
        return "no numeric roots in [-100, 100]".to_string();
    }
    let shown = solutions.roots.iter().take(24);
    let roots = shown
        .map(|root| {
            let value = if root.abs() < 1e-12 { 0.0 } else { *root };
            let text = format!("{value:.10}");
            text.trim_end_matches('0').trim_end_matches('.').to_string()
        })
        .collect::<Vec<_>>()
        .join(", ");
    let residual = solutions
        .residuals
        .iter()
        .map(|value| value.abs())
        .fold(0.0_f64, f64::max);
    let suffix = if solutions.roots.len() > 24 {
        format!(" (showing 24 of {})", solutions.roots.len())
    } else {
        String::new()
    };
    format!("numeric roots in [-100, 100]{suffix}: {roots}\nmax residual: {residual:.2e}")
}

fn render_solve(outcome: SolveOutcome) -> String {
    match outcome {
        SolveOutcome::All => "all values".to_string(),
        SolveOutcome::None => "no real solutions".to_string(),
        SolveOutcome::Roots(roots) => roots
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", "),
        SolveOutcome::Partial(roots) => format!(
            "{} (partial: remaining factor has degree above two)",
            roots
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

struct AstroTool {
    track: Track,
}

impl Tool for AstroTool {
    fn name(&self) -> &'static str {
        match self.track {
            Track::Western => "astro.western",
            Track::Vedic => "astro.vedic",
            Track::Bazi => "astro.bazi",
            Track::HumanDesign => "astro.hd",
        }
    }

    fn summary(&self) -> &'static str {
        match self.track {
            Track::Western => "Western natal chart",
            Track::Vedic => "Vedic chart, panchanga, and dasha",
            Track::Bazi => "BaZi four pillars and luck pillars",
            Track::HumanDesign => "Human Design bodygraph",
        }
    }

    fn run(&self, args: &BTreeMap<String, String>) -> Result<ToolOutput, ToolError> {
        let birth = BirthData {
            date: parse_date(required(args, "date")?)?,
            time: parse_time(required(args, "time")?)?,
            timezone: required(args, "tz")?.to_string(),
            latitude: parse_f64(required(args, "lat")?, "lat")?,
            longitude: parse_f64(required(args, "lon")?, "lon")?,
            altitude_m: optional(args, "alt")
                .map(|value| parse_f64(value, "alt"))
                .transpose()?
                .unwrap_or(0.0),
        };
        let mut request = ChartRequest::new(birth, self.track);
        if let Some(house) = optional(args, "house") {
            request.options.house_system = house.to_string();
        }
        if let Some(ayanamsha) = optional(args, "ayanamsha") {
            request.options.ayanamsha = ayanamsha.to_string();
        }
        if let Some(gender) = optional(args, "gender") {
            request.options.gender = gender.to_string();
        }
        request.options.true_solar = optional(args, "true_solar").is_some_and(is_true);
        request.options.include_stars = optional(args, "stars").is_some_and(is_true);

        let chart =
            now_astro::compute(&request).map_err(|error| ToolError::new(error.to_string()))?;
        let json =
            serde_json::to_value(&chart).map_err(|error| ToolError::new(error.to_string()))?;
        let text = serde_json::to_string_pretty(&json)
            .map_err(|error| ToolError::new(error.to_string()))?;
        Ok(ToolOutput {
            text,
            json: Some(json),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    pub tool: String,
    pub args: BTreeMap<String, String>,
}

/// Parse an explicit slash command. Returns `Ok(None)` for ordinary text.
pub fn parse_slash(text: &str) -> Result<Option<Invocation>, ToolError> {
    let Some(body) = text.trim().strip_prefix('/') else {
        return Ok(None);
    };
    let body = body.trim();
    if body.is_empty() {
        return Err(ToolError::new("slash command is empty"));
    }
    let (command, rest) = split_first(body);
    match command.to_ascii_lowercase().as_str() {
        "calc" => parse_calc(rest).map(Some),
        "astro" => parse_astro(rest).map(Some),
        other => Err(ToolError::new(format!("unknown command '/{other}'"))),
    }
}

fn parse_calc(rest: &str) -> Result<Invocation, ToolError> {
    let rest = rest.trim();
    if rest.is_empty() {
        return Err(ToolError::new("/calc needs an expression"));
    }
    let (mode, tail) = split_first(rest);
    let mode = mode.to_ascii_lowercase();
    let (tool, args) = match mode.as_str() {
        "eval" => ("calc.eval", expr_args(tail)),
        "simplify" => ("calc.simplify", expr_args(tail)),
        "expand" => ("calc.expand", expr_args(tail)),
        "factor" => ("calc.factor", variable_args(tail)),
        "solve" => ("calc.solve", variable_args(tail)),
        "diff" => ("calc.diff", variable_args(tail)),
        "factorint" | "totient" | "divisors" | "factorial" => {
            let name = if mode == "factorint" {
                "calc.factorint"
            } else {
                match mode.as_str() {
                    "totient" => "calc.totient",
                    "divisors" => "calc.divisors",
                    _ => "calc.factorial",
                }
            };
            let mut args = BTreeMap::new();
            args.insert("n".to_string(), unquote(tail.trim()).to_string());
            (name, args)
        }
        "binomial" => {
            let (n, tail) = split_first(tail.trim());
            let (k, _) = split_first(tail.trim());
            let mut args = BTreeMap::new();
            args.insert("n".to_string(), n.to_string());
            args.insert("k".to_string(), k.to_string());
            ("calc.binomial", args)
        }
        "modpow" => {
            let (base, tail) = split_first(tail.trim());
            let (exp, tail) = split_first(tail.trim());
            let (modulus, _) = split_first(tail.trim());
            let mut args = BTreeMap::new();
            args.insert("base".to_string(), base.to_string());
            args.insert("exp".to_string(), exp.to_string());
            args.insert("mod".to_string(), modulus.to_string());
            ("calc.modpow", args)
        }
        _ => {
            let expression = unquote(rest);
            if expression.contains('.') {
                ("calc.eval", expr_args(rest))
            } else {
                ("calc.simplify", expr_args(rest))
            }
        }
    };
    if args
        .get("expr")
        .is_some_and(|expression| expression.is_empty())
    {
        return Err(ToolError::new("/calc needs an expression"));
    }
    Ok(Invocation {
        tool: tool.to_string(),
        args,
    })
}

fn parse_astro(rest: &str) -> Result<Invocation, ToolError> {
    let (track, tail) = split_first(rest.trim());
    let track = track.to_ascii_lowercase();
    let (canonical, tool) = match track.as_str() {
        "western" | "west" => ("western", "astro.western"),
        "vedic" | "jyotish" => ("vedic", "astro.vedic"),
        "bazi" | "four_pillars" => ("bazi", "astro.bazi"),
        "hd" | "human_design" | "humandesign" => ("human_design", "astro.hd"),
        "" => return Err(ToolError::new("/astro needs a track")),
        other => {
            return Err(ToolError::new(format!(
                "unknown astro track '{other}'; use western, vedic, bazi, or hd"
            )));
        }
    };
    let mut args = BTreeMap::new();
    args.insert("track".to_string(), canonical.to_string());
    let tokens: Vec<&str> = tail.split_whitespace().collect();
    let mut index = 0;
    while index < tokens.len() {
        let token = tokens[index];
        let Some(flag) = token.strip_prefix("--") else {
            return Err(ToolError::new(format!(
                "unexpected astro argument '{token}'"
            )));
        };
        let key = flag.replace('-', "_");
        if key == "true_solar" || key == "stars" {
            args.insert(key, "true".to_string());
            index += 1;
            continue;
        }
        let Some(value) = tokens.get(index + 1) else {
            return Err(ToolError::new(format!("--{flag} needs a value")));
        };
        args.insert(key, unquote(value).to_string());
        index += 2;
    }
    Ok(Invocation {
        tool: tool.to_string(),
        args,
    })
}

fn expr_args(expression: &str) -> BTreeMap<String, String> {
    let mut args = BTreeMap::new();
    args.insert("expr".to_string(), unquote(expression.trim()));
    args
}

fn variable_args(expression: &str) -> BTreeMap<String, String> {
    let expression = expression.trim();
    let (expression, variable) = match expression.rsplit_once("--var") {
        Some((expression, variable)) => (
            expression.trim(),
            Some(variable.trim().trim_start_matches('=').trim()),
        ),
        None => (expression, None),
    };
    let mut args = expr_args(expression);
    if let Some(variable) = variable
        && !variable.is_empty()
    {
        args.insert("var".to_string(), variable.to_string());
    }
    args
}

fn split_first(text: &str) -> (&str, &str) {
    match text.split_once(char::is_whitespace) {
        Some((first, rest)) => (first, rest.trim()),
        None => (text, ""),
    }
}

fn unquote(text: &str) -> String {
    let bytes = text.as_bytes();
    if bytes.len() >= 2
        && ((bytes[0] == b'"' && bytes[bytes.len() - 1] == b'"')
            || (bytes[0] == b'\'' && bytes[bytes.len() - 1] == b'\''))
    {
        text[1..text.len() - 1].to_string()
    } else {
        text.to_string()
    }
}

fn required<'a>(args: &'a BTreeMap<String, String>, key: &str) -> Result<&'a str, ToolError> {
    args.get(key)
        .map(String::as_str)
        .ok_or_else(|| ToolError::new(format!("missing argument '{key}'")))
}

fn optional<'a>(args: &'a BTreeMap<String, String>, key: &str) -> Option<&'a str> {
    args.get(key).map(String::as_str)
}

fn parse_bigint(value: &str) -> Result<num_bigint::BigInt, ToolError> {
    number::parse_int(value).map_err(|error| ToolError::new(error.to_string()))
}

fn parse_u32(value: &str) -> Result<u32, ToolError> {
    value
        .parse()
        .map_err(|_| ToolError::new(format!("'{value}' is not a non-negative integer")))
}

fn parse_f64(value: &str, label: &str) -> Result<f64, ToolError> {
    value
        .parse()
        .map_err(|_| ToolError::new(format!("{label} '{value}' is not a number")))
}

fn parse_date(value: &str) -> Result<NaiveDate, ToolError> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| ToolError::new(format!("date '{value}' is not YYYY-MM-DD")))
}

fn parse_time(value: &str) -> Result<NaiveTime, ToolError> {
    NaiveTime::parse_from_str(value, "%H:%M")
        .or_else(|_| NaiveTime::parse_from_str(value, "%H:%M:%S"))
        .map_err(|_| ToolError::new(format!("time '{value}' is not HH:MM or HH:MM:SS")))
}

fn is_true(value: &str) -> bool {
    matches!(value, "true" | "1" | "yes")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    #[test]
    fn slash_calc_parses_modes() {
        let invocation = parse_slash("/calc solve x^2 - 5*x + 6 = 0")
            .unwrap()
            .unwrap();
        assert_eq!(invocation.tool, "calc.solve");
        assert_eq!(invocation.args["expr"], "x^2 - 5*x + 6 = 0");

        let invocation = parse_slash("/calc factorint 360").unwrap().unwrap();
        assert_eq!(invocation.tool, "calc.factorint");
        assert_eq!(invocation.args["n"], "360");

        let invocation = parse_slash("/calc 2^100").unwrap().unwrap();
        assert_eq!(invocation.tool, "calc.simplify");

        let invocation = parse_slash("/calc 9.8 - 9.11").unwrap().unwrap();
        assert_eq!(invocation.tool, "calc.eval");
    }

    #[test]
    fn slash_astro_parses_flags() {
        let invocation = parse_slash(
            "/astro bazi --date 1992-08-08 --time 16:49 --tz Asia/Bangkok --lat 16.05 --lon 101.28 --true-solar",
        )
        .unwrap()
        .unwrap();
        assert_eq!(invocation.tool, "astro.bazi");
        assert_eq!(invocation.args["track"], "bazi");
        assert_eq!(invocation.args["true_solar"], "true");
        assert_eq!(invocation.args["tz"], "Asia/Bangkok");
    }

    #[test]
    fn registry_runs_calc_and_reports_errors() {
        let registry = Registry::builtin();
        let output = registry
            .run("calc.solve", &args(&[("expr", "x^2 - 5*x + 6 = 0")]))
            .unwrap();
        assert_eq!(output.text, "2, 3");
        let error = registry
            .run("calc.factor", &args(&[("expr", "x^2 - y^2")]))
            .unwrap();
        assert_eq!(error.text, "(x + y)*(x - y)");
        assert!(registry.run("calc.nope", &BTreeMap::new()).is_err());
    }

    #[test]
    fn registry_returns_a_full_astro_chart() {
        let registry = Registry::builtin();
        let output = registry
            .run(
                "astro.western",
                &args(&[
                    ("date", "1992-08-08"),
                    ("time", "16:49"),
                    ("tz", "Asia/Bangkok"),
                    ("lat", "16.05"),
                    ("lon", "101.28"),
                ]),
            )
            .unwrap();
        let json = output.json.expect("chart json");
        assert_eq!(json["positions"].as_array().unwrap().len(), 12);
        assert_eq!(json["track"], "western");
    }
}
