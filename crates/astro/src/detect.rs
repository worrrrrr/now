//! Deterministic astrology intent detection. No model, no I/O.

use now_context::{
    Context, Detector, Domain, DomainMatch, Normalized, contains_any, find_clock_time,
    find_iso_date,
};

pub struct AstroDetector;

const BAZI: &[&str] = &[
    "bazi",
    "ba zi",
    "บาตี",
    "ปาจื่อ",
    "สี่เสา",
    "four pillars",
    "แปดอักษร",
];

const HUMAN_DESIGN: &[&str] = &[
    "human design",
    "humandesign",
    "ฮิวแมนดีไซน์",
    "hd chart",
    "rave chart",
    "rave bodygraph",
];

const VEDIC: &[&str] = &[
    "vedic",
    "jyotish",
    "เวท",
    "โหราศาสตร์อินเดีย",
    "นักษัตร",
    "นักษัตรของ",
];

const WESTERN: &[&str] = &[
    "western astrology",
    "astrology",
    "natal",
    "birth chart",
    "horoscope",
    "ดูดวง",
    "ดวง",
    "ราศี",
    "โหราศาสตร์",
    "ผังดาว",
];

impl Detector for AstroDetector {
    fn name(&self) -> &'static str {
        "astro"
    }

    fn detect(&self, input: &Normalized, _context: &Context) -> Option<DomainMatch> {
        if input.is_empty() {
            return None;
        }
        let lower = input.lower();
        let (track, tool, track_reason) = if contains_any(lower, BAZI) {
            ("bazi", "astro.bazi", "bazi keyword")
        } else if contains_any(lower, HUMAN_DESIGN) {
            ("human_design", "astro.hd", "human design keyword")
        } else if contains_any(lower, VEDIC) {
            ("vedic", "astro.vedic", "vedic keyword")
        } else if contains_any(lower, WESTERN) {
            ("western", "astro.western", "astrology keyword")
        } else {
            return None;
        };

        let date = find_iso_date(input.text());
        let time = find_clock_time(input.text());
        let (confidence, reason) = match (&date, &time) {
            (Some(_), Some(_)) => (92, format!("{track_reason} with date and time")),
            (Some(_), None) => (84, format!("{track_reason} with date, no time")),
            _ => (68, format!("{track_reason} without birth data")),
        };

        let mut matched = DomainMatch::new(
            Domain::Astro,
            if date.is_some() {
                "natal_chart"
            } else {
                "chart_request"
            },
            tool,
            confidence,
            reason,
        )
        .with_arg("track", track);
        if let Some(date) = date {
            matched = matched.with_arg("date", date);
        }
        if let Some(time) = time {
            matched = matched.with_arg("time", time);
        }
        Some(matched)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detect(text: &str) -> Option<DomainMatch> {
        AstroDetector.detect(&Normalized::new(text), &Context::default())
    }

    #[test]
    fn thai_birth_data_routes_to_western_by_default() {
        let m = detect("ดูดวง 1992-08-08 16:49").expect("astro match");
        assert_eq!(m.tool, "astro.western");
        assert_eq!(m.args["date"], "1992-08-08");
        assert_eq!(m.args["time"], "16:49");
        assert_eq!(m.confidence, 92);
    }

    #[test]
    fn tracks_are_selected_by_keyword() {
        assert_eq!(detect("ba zi 1992-08-08").unwrap().tool, "astro.bazi");
        assert_eq!(detect("human design 1992-08-08").unwrap().tool, "astro.hd");
        assert_eq!(detect("เวท 1992-08-08").unwrap().tool, "astro.vedic");
    }

    #[test]
    fn no_date_still_routes_but_with_lower_confidence() {
        let m = detect("ดูดวง").expect("astro match");
        assert_eq!(m.confidence, 68);
        assert!(!m.args.contains_key("date"));
    }

    #[test]
    fn calc_does_not_route_to_astro() {
        assert!(detect("solve x^2 - 1 = 0").is_none());
    }
}
