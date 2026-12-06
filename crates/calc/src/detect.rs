//! Deterministic calc intent detection. No model, no I/O.

use now_context::{
    Context, Detector, Domain, DomainMatch, Normalized, after_phrase, contains_any,
    find_expression, find_integer, single_variable,
};

pub struct CalcDetector;

const ASTRO_WORDS: &[&str] = &[
    "ดูดวง",
    "ดวง",
    "ราศี",
    "โหราศาสตร์",
    "วันเกิด",
    "นักษัตร",
    "เวท",
    "บาตี",
    "ปาจื่อ",
    "ฮิวแมนดีไซน์",
    "astrology",
    "natal",
    "birth chart",
    "horoscope",
    "bazi",
    "ba zi",
    "four pillars",
    "vedic",
    "jyotish",
    "human design",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Intent {
    Eval,
    Solve,
    Factor,
    FactorInt,
    Expand,
    Simplify,
    Diff,
}

impl Intent {
    fn tool(self) -> &'static str {
        match self {
            Self::Eval => "calc.eval",
            Self::Solve => "calc.solve",
            Self::Factor => "calc.factor",
            Self::FactorInt => "calc.factorint",
            Self::Expand => "calc.expand",
            Self::Simplify => "calc.simplify",
            Self::Diff => "calc.diff",
        }
    }

    fn needs_variable(self) -> bool {
        matches!(self, Self::Solve | Self::Factor | Self::Diff)
    }

    fn name(self) -> &'static str {
        match self {
            Self::Eval => "evaluate",
            Self::Solve => "solve",
            Self::Factor => "factor",
            Self::FactorInt => "factor_integer",
            Self::Expand => "expand",
            Self::Simplify => "simplify",
            Self::Diff => "differentiate",
        }
    }
}

impl Detector for CalcDetector {
    fn name(&self) -> &'static str {
        "calc"
    }

    fn detect(&self, input: &Normalized, _context: &Context) -> Option<DomainMatch> {
        if input.is_empty() || contains_any(input.lower(), ASTRO_WORDS) {
            return None;
        }

        let (intent, confidence, reason, remainder) = classify(input)?;

        if intent == Intent::FactorInt {
            let integer = find_integer(input.text())?;
            return Some(
                DomainMatch::new(
                    Domain::Calc,
                    intent.name(),
                    intent.tool(),
                    confidence,
                    reason,
                )
                .with_arg("n", integer),
            );
        }

        let candidate = remainder
            .as_deref()
            .and_then(find_expression)
            .or_else(|| find_expression(input.text()))?;
        let expression = clean_expression(&candidate);
        if !looks_calculable(&expression) {
            return None;
        }

        let tool = match intent {
            Intent::Eval if expression.contains('.') => "calc.eval",
            Intent::Eval => "calc.simplify",
            other => other.tool(),
        };

        let mut matched = DomainMatch::new(Domain::Calc, intent.name(), tool, confidence, reason)
            .with_arg("expr", expression.clone());

        if intent.needs_variable() {
            matched = matched.with_arg(
                "var",
                single_variable(&expression).unwrap_or_else(|| "x".to_string()),
            );
        }

        Some(matched)
    }
}

/// A follow-up expression after a previous calc turn. Kept behind a method so
/// the router can use it without making every detector know about sessions.
pub fn follow_up(input: &Normalized, context: &Context) -> Option<DomainMatch> {
    if context.last_domain != Some(Domain::Calc) {
        return None;
    }
    let expression = find_expression(input.text())?;
    let expression = clean_expression(&expression);
    if !looks_calculable(&expression) {
        return None;
    }
    Some(
        DomainMatch::new(
            Domain::Calc,
            "follow_up",
            "calc.simplify",
            60,
            "previous turn was calc",
        )
        .with_arg("expr", expression),
    )
}

fn classify(input: &Normalized) -> Option<(Intent, u8, &'static str, Option<String>)> {
    let lower = input.lower();
    let text = input.text();

    const FACTOR_INT: &[&str] = &[
        "factorint",
        "prime factor",
        "ตัวประกอบเฉพาะ",
        "แยกตัวประกอบจำนวนเต็ม",
    ];
    if contains_any(lower, FACTOR_INT) {
        return Some((Intent::FactorInt, 92, "prime factorisation keyword", None));
    }

    const SOLVE: &[&str] = &["solve", "แก้สมการ", "roots of", "รากของ", "หา roots"];
    if let Some(phrase) = SOLVE.iter().find(|phrase| lower.contains(**phrase)) {
        return Some((
            Intent::Solve,
            92,
            "solve keyword",
            after_phrase(text, phrase).map(str::to_string),
        ));
    }

    const FACTOR: &[&str] = &["factor", "แยกตัวประกอบ", "ตัวประกอบ"];
    if let Some(phrase) = FACTOR.iter().find(|phrase| lower.contains(**phrase)) {
        return Some((
            Intent::Factor,
            90,
            "factor keyword",
            after_phrase(text, phrase).map(str::to_string),
        ));
    }

    const EXPAND: &[&str] = &["expand", "กระจาย"];
    if let Some(phrase) = EXPAND.iter().find(|phrase| lower.contains(**phrase)) {
        return Some((
            Intent::Expand,
            90,
            "expand keyword",
            after_phrase(text, phrase).map(str::to_string),
        ));
    }

    const SIMPLIFY: &[&str] = &["simplify", "จัดรูป", "ลดรูป"];
    if let Some(phrase) = SIMPLIFY.iter().find(|phrase| lower.contains(**phrase)) {
        return Some((
            Intent::Simplify,
            88,
            "simplify keyword",
            after_phrase(text, phrase).map(str::to_string),
        ));
    }

    const DIFF: &[&str] = &["differentiate", "derivative", "diff", "หาอนุพันธ์", "อนุพันธ์"];
    if let Some(phrase) = DIFF.iter().find(|phrase| lower.contains(**phrase)) {
        return Some((
            Intent::Diff,
            90,
            "derivative keyword",
            after_phrase(text, phrase).map(str::to_string),
        ));
    }

    const CALC: &[&str] = &[
        "calculate",
        "compute",
        "calc",
        "คำนวณ",
        "คิด",
        "เท่าไหร่",
        "เท่ากับ",
        "ผลลัพธ์",
    ];
    if let Some(phrase) = CALC.iter().find(|phrase| lower.contains(**phrase)) {
        return Some((
            Intent::Eval,
            85,
            "calculation keyword",
            after_phrase(text, phrase).map(str::to_string),
        ));
    }

    let expression = find_expression(text)?;
    let expression = clean_expression(&expression);
    if expression.contains('=') {
        return Some((Intent::Solve, 84, "equation in the input", None));
    }
    if has_operator(&expression) {
        return Some((Intent::Eval, 80, "arithmetic expression", None));
    }
    if expression
        .chars()
        .all(|character| character.is_ascii_digit())
    {
        return Some((Intent::Eval, 62, "bare number", None));
    }
    None
}

fn clean_expression(candidate: &str) -> String {
    let mut expression = candidate.trim();
    for prefix in [
        "solve",
        "calculate",
        "compute",
        "calc",
        "factor",
        "expand",
        "simplify",
        "differentiate",
        "derivative",
        "diff",
        "ของ",
        "the",
    ] {
        if let Some(rest) = expression.strip_prefix(prefix) {
            let rest = rest.trim_start();
            if rest.len() != expression.len() {
                expression = rest;
            }
        }
    }
    expression
        .trim()
        .trim_end_matches(['?', ' ', ':', '='])
        .trim()
        .to_string()
}

fn has_operator(expression: &str) -> bool {
    expression
        .chars()
        .any(|character| matches!(character, '+' | '-' | '*' | '/' | '^' | '%' | '='))
}

fn looks_calculable(expression: &str) -> bool {
    if expression.is_empty() {
        return false;
    }
    let has_digit = expression
        .chars()
        .any(|character| character.is_ascii_digit());
    let has_operator = has_operator(expression);
    let has_letter = expression
        .chars()
        .any(|character| character.is_ascii_alphabetic());
    (has_digit && (has_operator || has_letter))
        || (has_operator && has_letter)
        || expression.contains('=')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detect(text: &str) -> Option<DomainMatch> {
        CalcDetector.detect(&Normalized::new(text), &Context::default())
    }

    #[test]
    fn detects_thai_and_english_calculations() {
        let m = detect("คำนวณ 9.8 - 9.11 ให้หน่อย").expect("calc match");
        assert_eq!(m.tool, "calc.eval");
        assert_eq!(m.args["expr"], "9.8 - 9.11");
        let m = detect("solve x^2 - 5*x + 6 = 0").expect("solve match");
        assert_eq!(m.tool, "calc.solve");
        assert_eq!(m.args["var"], "x");
    }

    #[test]
    fn decimal_inputs_use_the_decimal_engine() {
        let m = detect("9.8 - 9.11").expect("calc match");
        assert_eq!(m.tool, "calc.eval");
    }

    #[test]
    fn detects_factor_and_factorint() {
        let m = detect("แยกตัวประกอบ x^3 - 6*x^2 + 11*x - 6").expect("factor match");
        assert_eq!(m.tool, "calc.factor");
        let m = detect("factorint 360").expect("factorint match");
        assert_eq!(m.tool, "calc.factorint");
        assert_eq!(m.args["n"], "360");
    }

    #[test]
    fn astro_text_never_routes_to_calc() {
        assert!(detect("ดูดวง 1992-08-08 16:49").is_none());
        assert!(detect("birth chart 1992-08-08").is_none());
    }

    #[test]
    fn follow_up_uses_session_context() {
        let context = Context {
            last_domain: Some(Domain::Calc),
            session: None,
        };
        let m = follow_up(&Normalized::new("x^2 - 1"), &context).expect("follow-up");
        assert_eq!(m.tool, "calc.simplify");
    }
}
