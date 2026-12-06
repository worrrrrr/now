use serde::{Deserialize, Serialize};

use crate::types::signed_delta;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AspectKind {
    Conjunction,
    Semisextile,
    Sextile,
    Semisquare,
    Square,
    Trine,
    Sesquiquadrate,
    Quincunx,
    Opposition,
}

impl AspectKind {
    pub const fn angle(self) -> f64 {
        match self {
            Self::Conjunction => 0.0,
            Self::Semisextile => 30.0,
            Self::Sextile => 60.0,
            Self::Semisquare => 45.0,
            Self::Square => 90.0,
            Self::Trine => 120.0,
            Self::Sesquiquadrate => 135.0,
            Self::Quincunx => 150.0,
            Self::Opposition => 180.0,
        }
    }

    pub const fn orb(self) -> f64 {
        match self {
            Self::Conjunction => 8.0,
            Self::Semisextile => 2.0,
            Self::Sextile => 6.0,
            Self::Semisquare => 2.0,
            Self::Square => 7.0,
            Self::Trine => 8.0,
            Self::Sesquiquadrate => 2.0,
            Self::Quincunx => 3.0,
            Self::Opposition => 8.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Aspect {
    pub a: String,
    pub b: String,
    pub kind: AspectKind,
    pub angle: f64,
    pub orb: f64,
}

/// Detect the tightest major aspect between two ecliptic longitudes.
pub fn detect_aspect(a: f64, b: f64) -> Option<Aspect> {
    let separation = signed_delta(a, b).abs();
    let mut best: Option<Aspect> = None;
    for kind in [
        AspectKind::Conjunction,
        AspectKind::Semisextile,
        AspectKind::Sextile,
        AspectKind::Semisquare,
        AspectKind::Square,
        AspectKind::Trine,
        AspectKind::Sesquiquadrate,
        AspectKind::Quincunx,
        AspectKind::Opposition,
    ] {
        let orb = (separation - kind.angle()).abs();
        if orb <= kind.orb() {
            let candidate = Aspect {
                a: String::new(),
                b: String::new(),
                kind,
                angle: kind.angle(),
                orb,
            };
            if best
                .as_ref()
                .is_none_or(|current| candidate.orb < current.orb)
            {
                best = Some(candidate);
            }
        }
    }
    best
}

pub fn between(a: &str, b: &str, lng_a: f64, lng_b: f64) -> Option<Aspect> {
    detect_aspect(lng_a, lng_b).map(|aspect| Aspect {
        a: a.to_string(),
        b: b.to_string(),
        ..aspect
    })
}
