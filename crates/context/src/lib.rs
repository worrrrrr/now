//! Input normalisation and the contract between detectors and the router.
//!
//! Everything here is pure. It never reads time, environment, files, or a model.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Domain {
    Calc,
    Astro,
}

impl Domain {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Calc => "calc",
            Self::Astro => "astro",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "calc" => Some(Self::Calc),
            "astro" => Some(Self::Astro),
            _ => None,
        }
    }
}

/// The original input plus its canonical form. `raw` is never rewritten.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Normalized {
    raw: String,
    text: String,
    lower: String,
}

impl Normalized {
    pub fn new(raw: impl Into<String>) -> Self {
        let raw = raw.into();
        let text = normalize(&raw);
        let lower = text.to_lowercase();
        Self { raw, text, lower }
    }

    pub fn raw(&self) -> &str {
        &self.raw
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn lower(&self) -> &str {
        &self.lower
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
}

fn normalize(raw: &str) -> String {
    let nfc: String = raw.nfc().collect();
    let mut output = String::with_capacity(nfc.len());
    let mut space = false;
    for character in nfc.trim().chars() {
        if character.is_whitespace() {
            space = true;
        } else {
            if space && !output.is_empty() {
                output.push(' ');
            }
            space = false;
            output.push(character);
        }
    }
    output
}

/// Session state that a deterministic detector may use for follow-ups.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Context {
    pub last_domain: Option<Domain>,
    pub session: Option<String>,
}

/// One detector's proposal. Confidence is in percent, so routing stays integer
/// and deterministic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainMatch {
    pub domain: Domain,
    pub intent: String,
    pub tool: String,
    pub confidence: u8,
    pub args: BTreeMap<String, String>,
    pub reason: String,
}

impl DomainMatch {
    pub fn new(
        domain: Domain,
        intent: impl Into<String>,
        tool: impl Into<String>,
        confidence: u8,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            domain,
            intent: intent.into(),
            tool: tool.into(),
            confidence,
            args: BTreeMap::new(),
            reason: reason.into(),
        }
    }

    pub fn with_arg(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.args.insert(key.into(), value.into());
        self
    }
}

/// Domain crates implement this. The router never parses user text itself.
pub trait Detector {
    fn name(&self) -> &'static str;
    fn detect(&self, input: &Normalized, context: &Context) -> Option<DomainMatch>;
}

/// Collapse whitespace without changing any other character.
pub fn collapse_whitespace(text: &str) -> String {
    normalize(text)
}

pub fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

/// Remove ISO dates and clock times before looking for arithmetic. Prevents
/// `1992-08-08` from being read as subtraction.
pub fn strip_temporal(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        if let Some(length) = iso_date_at(&chars, index) {
            output.push(' ');
            index += length;
            continue;
        }
        if let Some(length) = clock_time_at(&chars, index) {
            output.push(' ');
            index += length;
            continue;
        }
        output.push(chars[index]);
        index += 1;
    }
    output
}

fn iso_date_at(chars: &[char], index: usize) -> Option<usize> {
    if index + 10 > chars.len() {
        return None;
    }
    let candidate = &chars[index..index + 10];
    if !candidate[..4].iter().all(char::is_ascii_digit)
        || candidate[4] != '-'
        || candidate[7] != '-'
        || !candidate[5..7].iter().all(char::is_ascii_digit)
        || !candidate[8..10].iter().all(char::is_ascii_digit)
    {
        return None;
    }
    if index > 0 && chars[index - 1].is_ascii_digit() {
        return None;
    }
    if index + 10 < chars.len() && chars[index + 10].is_ascii_digit() {
        return None;
    }
    let month: u32 = candidate[5..7].iter().collect::<String>().parse().ok()?;
    let day: u32 = candidate[8..10].iter().collect::<String>().parse().ok()?;
    if (1..=12).contains(&month) && (1..=31).contains(&day) {
        Some(10)
    } else {
        None
    }
}

fn clock_time_at(chars: &[char], index: usize) -> Option<usize> {
    if index > 0 && chars[index - 1].is_ascii_digit() {
        return None;
    }
    let mut cursor = index;
    let mut digits = 0;
    while cursor < chars.len() && chars[cursor].is_ascii_digit() && digits < 2 {
        cursor += 1;
        digits += 1;
    }
    if digits == 0 || cursor >= chars.len() || chars[cursor] != ':' {
        return None;
    }
    cursor += 1;
    let mut minutes = 0;
    while cursor < chars.len() && chars[cursor].is_ascii_digit() && minutes < 2 {
        cursor += 1;
        minutes += 1;
    }
    if minutes != 2 {
        return None;
    }
    if cursor + 2 < chars.len()
        && chars[cursor] == ':'
        && chars[cursor + 1].is_ascii_digit()
        && chars[cursor + 2].is_ascii_digit()
    {
        cursor += 3;
    }
    Some(cursor - index)
}

/// First ISO date in the text, as YYYY-MM-DD.
pub fn find_iso_date(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        if let Some(length) = iso_date_at(&chars, index) {
            return Some(chars[index..index + length].iter().collect());
        }
        index += 1;
    }
    None
}

/// First clock time in the text, as HH:MM or HH:MM:SS.
pub fn find_clock_time(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        if let Some(length) = clock_time_at(&chars, index) {
            return Some(chars[index..index + length].iter().collect());
        }
        index += 1;
    }
    None
}

/// Longest run of expression characters that contains a digit. Temporal spans
/// are removed first, and a run with a colon is rejected.
pub fn find_expression(text: &str) -> Option<String> {
    let cleaned = strip_temporal(text);
    let mut best: Option<String> = None;
    let mut current = String::new();
    for character in cleaned.chars() {
        if is_expression_char(character) {
            current.push(character);
        } else {
            consider(&mut best, &mut current);
        }
    }
    consider(&mut best, &mut current);
    best
}

fn is_expression_char(character: char) -> bool {
    character.is_ascii_alphanumeric()
        || matches!(
            character,
            ' ' | '_' | '.' | '+' | '-' | '*' | '/' | '^' | '(' | ')' | ',' | '=' | '%' | '!'
        )
}

fn consider(best: &mut Option<String>, current: &mut String) {
    let trimmed = current.trim();
    if trimmed.chars().any(|character| character.is_ascii_digit())
        && !trimmed.contains(':')
        && trimmed.len() > best.as_ref().map_or(0, String::len)
    {
        *best = Some(trimmed.to_string());
    }
    current.clear();
}

const FUNCTION_NAMES: &[&str] = &[
    "sqrt",
    "sin",
    "cos",
    "tan",
    "asin",
    "acos",
    "atan",
    "ln",
    "log",
    "log10",
    "exp",
    "abs",
    "pow",
    "min",
    "max",
    "mod",
    "round",
    "floor",
    "ceil",
    "factorial",
    "gcd",
    "lcm",
    "sum",
    "product",
    "avg",
    "sign",
    "trunc",
    "frac",
    "hypot",
    "root",
    "percent",
    "clamp",
];

const CONSTANT_NAMES: &[&str] = &["pi", "tau", "e", "phi", "ans"];

/// The single free variable in an expression, ignoring function names and
/// constants. Returns None when there are zero or several variables.
pub fn single_variable(expression: &str) -> Option<String> {
    let mut variables: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut flush = |word: &mut String| {
        if !word.is_empty() {
            let name = word.to_lowercase();
            if !FUNCTION_NAMES.contains(&name.as_str())
                && !CONSTANT_NAMES.contains(&name.as_str())
                && !variables.contains(&name)
            {
                variables.push(name);
            }
            word.clear();
        }
    };
    for character in expression.chars() {
        if character.is_ascii_alphabetic() {
            word.push(character);
        } else {
            flush(&mut word);
        }
    }
    flush(&mut word);
    if variables.len() == 1 {
        variables.pop()
    } else {
        None
    }
}

/// Longest run of digits, used for integer commands.
pub fn find_integer(text: &str) -> Option<String> {
    let mut best = String::new();
    let mut current = String::new();
    for character in text.chars() {
        if character.is_ascii_digit() {
            current.push(character);
        } else {
            if current.len() > best.len() {
                best = current.clone();
            }
            current.clear();
        }
    }
    if current.len() > best.len() {
        best = current;
    }
    if best.is_empty() { None } else { Some(best) }
}

/// Strip a leading phrase and return the remainder, preserving the original text.
pub fn after_phrase<'a>(text: &'a str, phrase: &str) -> Option<&'a str> {
    let lower = text.to_lowercase();
    let position = lower.find(&phrase.to_lowercase())?;
    let start = position + phrase.len();
    text.get(start..).map(str::trim)
}

impl fmt::Display for Domain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalization_keeps_raw_and_collapses_spaces() {
        let normalized = Normalized::new("  แก้สมการ   x^2  ");
        assert_eq!(normalized.raw(), "  แก้สมการ   x^2  ");
        assert_eq!(normalized.text(), "แก้สมการ x^2");
    }

    #[test]
    fn dates_are_not_subtraction() {
        assert_eq!(
            find_iso_date("born 1992-08-08 16:49"),
            Some("1992-08-08".into())
        );
        assert_eq!(
            find_clock_time("born 1992-08-08 16:49"),
            Some("16:49".into())
        );
        assert_eq!(find_expression("1992-08-08 16:49"), None);
    }

    #[test]
    fn expression_extraction_stops_at_thai() {
        assert_eq!(
            find_expression("คำนวณ 9.8 - 9.11 ให้หน่อย"),
            Some("9.8 - 9.11".into())
        );
        assert_eq!(
            find_expression("solve x^2 - 5*x + 6 = 0"),
            Some("solve x^2 - 5*x + 6 = 0".into())
        );
    }

    #[test]
    fn variable_detection_ignores_functions_and_constants() {
        assert_eq!(single_variable("x^2 + sin(x) + pi"), Some("x".into()));
        assert_eq!(single_variable("2 + 2"), None);
        assert_eq!(single_variable("x + y"), None);
    }
}
