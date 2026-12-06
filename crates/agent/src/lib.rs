//! The zero-token agent: normalise, detect, route, execute. No model is involved.

use std::collections::BTreeMap;

use now_astro::detect::AstroDetector;
use now_calc::detect::CalcDetector;
use now_command::{Registry, ToolOutput, parse_slash};
use now_context::{Context, Detector, Domain, DomainMatch, Normalized};
use serde::Serialize;

const MIN_CONFIDENCE: u8 = 60;
const MARGIN: u8 = 10;

#[derive(Debug, Clone, Default)]
pub struct Options {
    pub timezone: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub place: Option<String>,
}

impl Options {
    pub fn birth(timezone: impl Into<String>, latitude: f64, longitude: f64) -> Self {
        Self {
            timezone: Some(timezone.into()),
            latitude: Some(latitude),
            longitude: Some(longitude),
            place: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Execution {
    Direct,
    Agent,
}

impl Execution {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Agent => "agent",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Route {
    pub execution: Execution,
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<Domain>,
    pub tool: String,
    pub intent: String,
    pub confidence: u8,
    pub reason: String,
    pub args: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
pub enum Decision {
    Execute(Route),
    Clarify {
        reason: String,
        candidates: Vec<Route>,
    },
    NeedsInput {
        tool: String,
        missing: Vec<String>,
    },
}

#[derive(Debug, Clone)]
pub enum Outcome {
    Resolved {
        route: Route,
        output: ToolOutput,
    },
    Clarify {
        reason: String,
        candidates: Vec<Route>,
    },
    NeedsInput {
        tool: String,
        missing: Vec<String>,
    },
    Failed {
        route: Route,
        message: String,
    },
}

pub struct Router {
    registry: Registry,
    detectors: Vec<Box<dyn Detector>>,
}

impl Default for Router {
    fn default() -> Self {
        Self::new()
    }
}

impl Router {
    pub fn new() -> Self {
        Self {
            registry: Registry::builtin(),
            detectors: vec![Box::new(CalcDetector), Box::new(AstroDetector)],
        }
    }

    pub fn registry(&self) -> &Registry {
        &self.registry
    }

    pub fn route(&self, raw: &str, context: &Context, options: &Options) -> Decision {
        let input = Normalized::new(raw);
        if input.is_empty() {
            return Decision::Clarify {
                reason: "empty input".to_string(),
                candidates: Vec::new(),
            };
        }

        if input.text().starts_with('/') {
            return match parse_slash(input.text()) {
                Ok(Some(invocation)) => {
                    let route = Route {
                        execution: Execution::Direct,
                        source: "command".to_string(),
                        domain: domain_of(&invocation.tool),
                        tool: invocation.tool,
                        intent: "slash_command".to_string(),
                        confidence: 100,
                        reason: "explicit slash command".to_string(),
                        args: invocation.args,
                    };
                    self.validate(route, options, input.text())
                }
                Ok(None) => self.detect(&input, context, options),
                Err(error) => Decision::Clarify {
                    reason: error.to_string(),
                    candidates: Vec::new(),
                },
            };
        }

        self.detect(&input, context, options)
    }

    fn detect(&self, input: &Normalized, context: &Context, options: &Options) -> Decision {
        let mut matches: Vec<DomainMatch> = self
            .detectors
            .iter()
            .filter_map(|detector| detector.detect(input, context))
            .collect();

        if matches.is_empty()
            && let Some(follow_up) = now_calc::detect::follow_up(input, context)
        {
            matches.push(follow_up);
        }

        if matches.is_empty() {
            return Decision::Clarify {
                reason: "no deterministic route matched".to_string(),
                candidates: Vec::new(),
            };
        }

        matches.sort_by(|left, right| {
            right
                .confidence
                .cmp(&left.confidence)
                .then_with(|| left.tool.cmp(&right.tool))
        });

        let top = matches[0].clone();
        let candidates: Vec<Route> = matches.iter().map(Route::from_match).collect();

        if top.confidence < MIN_CONFIDENCE {
            return Decision::Clarify {
                reason: format!(
                    "best match {} is below confidence {MIN_CONFIDENCE}",
                    top.tool
                ),
                candidates,
            };
        }
        if let Some(second) = matches.get(1)
            && top.confidence.saturating_sub(second.confidence) < MARGIN
        {
            return Decision::Clarify {
                reason: format!(
                    "ambiguous: {} ({}) and {} ({}) are too close",
                    top.tool, top.confidence, second.tool, second.confidence
                ),
                candidates,
            };
        }

        self.validate(Route::from_match(&top), options, input.text())
    }

    fn validate(&self, mut route: Route, options: &Options, text: &str) -> Decision {
        if route.tool.starts_with("astro.") {
            let mut missing = Vec::new();
            if let Some(place) = &options.place {
                route
                    .args
                    .entry("place".to_string())
                    .or_insert_with(|| place.clone());
            }
            let needs_coordinates = options.timezone.is_none()
                || options.latitude.is_none()
                || options.longitude.is_none();
            let mut resolved_place = None;
            if needs_coordinates {
                if let Some(query) = options.place.as_deref() {
                    match now_geo::resolve(query) {
                        Ok(place) => resolved_place = Some(place),
                        Err(error) => {
                            return Decision::Clarify {
                                reason: error.to_string(),
                                candidates: Vec::new(),
                            };
                        }
                    }
                } else if let Some(place) = now_geo::find_in_text(text) {
                    resolved_place = Some(place);
                }
            }
            if let Some(place) = resolved_place {
                route
                    .args
                    .entry("place".to_string())
                    .or_insert_with(|| place.label());
                if options.timezone.is_none() {
                    route.args.entry("tz".to_string()).or_insert(place.timezone);
                }
                if options.latitude.is_none() {
                    route
                        .args
                        .entry("lat".to_string())
                        .or_insert_with(|| format!("{:.6}", place.latitude));
                }
                if options.longitude.is_none() {
                    route
                        .args
                        .entry("lon".to_string())
                        .or_insert_with(|| format!("{:.6}", place.longitude));
                }
            }
            for key in ["date", "time"] {
                if !route.args.contains_key(key) {
                    missing.push(key.to_string());
                }
            }
            if options.timezone.is_some() {
                route
                    .args
                    .entry("tz".to_string())
                    .or_insert_with(|| options.timezone.clone().unwrap_or_default());
            } else if !route.args.contains_key("tz") {
                missing.push("tz".to_string());
            }
            if let Some(latitude) = options.latitude {
                route
                    .args
                    .entry("lat".to_string())
                    .or_insert_with(|| format!("{latitude:.6}"));
            } else if !route.args.contains_key("lat") {
                missing.push("lat".to_string());
            }
            if let Some(longitude) = options.longitude {
                route
                    .args
                    .entry("lon".to_string())
                    .or_insert_with(|| format!("{longitude:.6}"));
            } else if !route.args.contains_key("lon") {
                missing.push("lon".to_string());
            }
            if !missing.is_empty() {
                return Decision::NeedsInput {
                    tool: route.tool,
                    missing,
                };
            }
        }
        Decision::Execute(route)
    }

    pub fn answer(&self, raw: &str, context: &Context, options: &Options) -> Outcome {
        self.answer_with_tools(raw, context, options, None)
    }

    /// Run a route only when the agent's tool list allows it. `["*"]` means all.
    pub fn answer_with_tools(
        &self,
        raw: &str,
        context: &Context,
        options: &Options,
        allowed_tools: Option<&[String]>,
    ) -> Outcome {
        match self.route(raw, context, options) {
            Decision::Execute(route) => {
                if let Some(allowed) = allowed_tools
                    && !allowed
                        .iter()
                        .any(|tool| tool == "*" || tool == &route.tool)
                {
                    let message = format!("tool '{}' is not enabled for this agent", route.tool);
                    return Outcome::Failed { route, message };
                }
                match self.registry.run(&route.tool, &route.args) {
                    Ok(output) => Outcome::Resolved { route, output },
                    Err(error) => Outcome::Failed {
                        route,
                        message: error.to_string(),
                    },
                }
            }
            Decision::Clarify { reason, candidates } => Outcome::Clarify { reason, candidates },
            Decision::NeedsInput { tool, missing } => Outcome::NeedsInput { tool, missing },
        }
    }
}

impl Route {
    fn from_match(matched: &DomainMatch) -> Self {
        Self {
            execution: Execution::Direct,
            source: "detector".to_string(),
            domain: Some(matched.domain),
            tool: matched.tool.clone(),
            intent: matched.intent.clone(),
            confidence: matched.confidence,
            reason: matched.reason.clone(),
            args: matched.args.clone(),
        }
    }
}

impl Outcome {
    /// Stable JSON for persistence and the route inspector.
    pub fn route_json(&self) -> serde_json::Value {
        match self {
            Self::Resolved { route, .. } | Self::Failed { route, .. } => {
                serde_json::to_value(route).unwrap_or(serde_json::Value::Null)
            }
            Self::Clarify { reason, candidates } => serde_json::json!({
                "decision": "clarify",
                "reason": reason,
                "candidates": candidates,
            }),
            Self::NeedsInput { tool, missing } => serde_json::json!({
                "decision": "needs_input",
                "domain": if tool.starts_with("astro.") { "astro" } else { "calc" },
                "tool": tool,
                "missing": missing,
            }),
        }
    }

    pub fn answer(&self) -> String {
        match self {
            Self::Resolved { output, .. } => output.text.clone(),
            Self::Failed { message, .. } => format!("error: {message}"),
            Self::Clarify { reason, .. } => format!("clarify: {reason}"),
            Self::NeedsInput { missing, .. } => format!("missing: {}", missing.join(", ")),
        }
    }

    pub fn route_line(&self) -> String {
        match self {
            Self::Resolved { route, .. } | Self::Failed { route, .. } => format!(
                "{}  {}  confidence={}  source={}  reason={}",
                route.tool,
                route.execution.as_str(),
                route.confidence,
                route.source,
                route.reason
            ),
            Self::Clarify { reason, .. } => format!("clarify  reason={reason}"),
            Self::NeedsInput { tool, .. } => format!("{tool}  needs input"),
        }
    }

    pub fn status_code(&self) -> u8 {
        match self {
            Self::Resolved { .. } => 0,
            Self::Failed { .. } => 1,
            Self::Clarify { .. } | Self::NeedsInput { .. } => 2,
        }
    }
}

fn domain_of(tool: &str) -> Option<Domain> {
    if tool.starts_with("calc.") {
        Some(Domain::Calc)
    } else if tool.starts_with("astro.") {
        Some(Domain::Astro)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn birth() -> Options {
        Options::birth("Asia/Bangkok", 16.05, 101.28)
    }

    #[test]
    fn thai_solve_routes_without_a_model() {
        let router = Router::new();
        let outcome = router.answer(
            "แก้สมการ x^2 - 5*x + 6 = 0",
            &Context::default(),
            &Options::default(),
        );
        let Outcome::Resolved { route, output } = outcome else {
            panic!("expected resolved route");
        };
        assert_eq!(route.tool, "calc.solve");
        assert_eq!(route.execution, Execution::Direct);
        assert_eq!(route.source, "detector");
        assert_eq!(output.text, "2, 3");
    }

    #[test]
    fn arithmetic_uses_the_decimal_engine() {
        let router = Router::new();
        let outcome = router.answer("9.8 - 9.11", &Context::default(), &Options::default());
        let Outcome::Resolved { route, output } = outcome else {
            panic!("expected resolved route");
        };
        assert_eq!(route.tool, "calc.eval");
        assert_eq!(output.text, "0.69");
    }

    #[test]
    fn astro_without_location_asks_for_input() {
        let router = Router::new();
        let outcome = router.answer(
            "ดูดวง 1992-08-08 16:49",
            &Context::default(),
            &Options::default(),
        );
        let Outcome::NeedsInput { tool, missing } = outcome else {
            panic!("expected missing input");
        };
        assert_eq!(tool, "astro.western");
        assert_eq!(missing, vec!["tz", "lat", "lon"]);
    }

    #[test]
    fn astro_with_location_returns_a_chart() {
        let router = Router::new();
        let outcome = router.answer("ดูดวง 1992-08-08 16:49", &Context::default(), &birth());
        let Outcome::Resolved { route, output } = outcome else {
            panic!("expected resolved astro route");
        };
        assert_eq!(route.tool, "astro.western");
        let json = output.json.expect("chart json");
        assert_eq!(json["track"], "western");
        assert_eq!(json["positions"].as_array().unwrap().len(), 12);
    }

    #[test]
    fn place_name_fills_coordinates_from_the_dataset() {
        let router = Router::new();
        let outcome = router.answer(
            "ดูดวงที่เชียงใหม่ 1992-08-08 16:49",
            &Context::default(),
            &Options::default(),
        );
        let Outcome::Resolved { route, output } = outcome else {
            panic!("expected resolved astro route");
        };
        assert!(route.args["place"].contains("Chiang Mai"));
        assert_eq!(route.args["tz"], "Asia/Bangkok");
        assert_eq!(output.json.unwrap()["track"], "western");
    }

    #[test]
    fn agent_tool_allowlist_denies_a_tool() {
        let router = Router::new();
        let denied = vec!["astro.*".to_string()];
        let outcome = router.answer_with_tools(
            "2 + 2",
            &Context::default(),
            &Options::default(),
            Some(&denied),
        );
        let Outcome::Failed { route, message } = outcome else {
            panic!("expected a denied route");
        };
        assert_eq!(route.tool, "calc.simplify");
        assert!(message.contains("not enabled"));
    }

    #[test]
    fn transcendental_equations_stay_direct_and_numeric() {
        let router = Router::new();
        let outcome = router.answer("3^x = x^9", &Context::default(), &Options::default());
        let Outcome::Resolved { route, output } = outcome else {
            panic!("expected resolved direct route");
        };
        assert_eq!(route.execution, Execution::Direct);
        assert!(output.text.contains("numeric roots"));
        assert!(output.text.contains("27"));
    }

    #[test]
    fn slash_commands_bypass_detectors() {
        let router = Router::new();
        let outcome = router.answer(
            "/calc factorint 360",
            &Context::default(),
            &Options::default(),
        );
        let Outcome::Resolved { route, output } = outcome else {
            panic!("expected resolved route");
        };
        assert_eq!(route.source, "command");
        assert_eq!(output.text, "2^3 * 3^2 * 5");
    }

    #[test]
    fn follow_up_uses_the_previous_domain() {
        let router = Router::new();
        let context = Context {
            last_domain: Some(Domain::Calc),
            session: None,
        };
        let outcome = router.answer("x^2 - 1", &context, &Options::default());
        let Outcome::Resolved { route, .. } = outcome else {
            panic!("expected resolved route, got {outcome:?}");
        };
        assert_eq!(route.tool, "calc.simplify");
    }

    #[test]
    fn a_date_alone_is_ambiguous_not_arithmetic() {
        let router = Router::new();
        let decision = router.route("1992-08-08", &Context::default(), &Options::default());
        assert!(matches!(decision, Decision::Clarify { .. }));
    }

    #[test]
    fn repeated_routing_is_identical() {
        let router = Router::new();
        let first = router.route(
            "solve x^2 - 1 = 0",
            &Context::default(),
            &Options::default(),
        );
        let second = router.route(
            "solve x^2 - 1 = 0",
            &Context::default(),
            &Options::default(),
        );
        let (Decision::Execute(first), Decision::Execute(second)) = (first, second) else {
            panic!("expected routes");
        };
        assert_eq!(first.tool, second.tool);
        assert_eq!(first.args, second.args);
    }
}
