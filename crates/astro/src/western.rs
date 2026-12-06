use astro_calc_core::{Body, CoordSystem, Ephemeris, GeoPos, JdUt, Perspective, star_by_name};
use serde::Serialize;

use crate::aspects::{self, Aspect};
use crate::error::AstroError;
use crate::types::{
    BodyPosition, Cusp, degree_in_sign, norm360, sign_index, sign_name, signed_delta,
};

pub const BODY_LIST: &str = "su,mo,me,ve,ma,ju,sa,ur,ne,pl,ra,ke";

/// Longitude, latitude, daily speed for one body, with a Pluto fallback when the
/// analytic ephemeris has no Pluto segment.
pub fn body_vector(
    eph: &Ephemeris,
    body: Body,
    jd: JdUt,
    geo: GeoPos,
) -> Result<(f64, f64, f64), AstroError> {
    match eph.calc_position(
        body,
        jd,
        geo,
        CoordSystem::Ecliptic,
        Perspective::Geocentric,
    ) {
        Ok(position) => Ok((position.lng, position.lat, position.lng_speed)),
        Err(error) if body == Body::Pluto => {
            let sun = eph
                .calc_position(
                    Body::Sun,
                    jd,
                    geo,
                    CoordSystem::Ecliptic,
                    Perspective::Geocentric,
                )
                .map_err(|e| AstroError::Ephemeris(e.to_string()))?;
            let (longitude, latitude) = crate::pluto::geocentric(jd.value(), sun.lng, sun.dist);
            let _ = error;
            Ok((longitude, latitude, 0.0))
        }
        Err(error) => Err(AstroError::Ephemeris(error.to_string())),
    }
}

pub fn positions(
    eph: &Ephemeris,
    jd: JdUt,
    geo: GeoPos,
    house_of: impl Fn(f64) -> u8,
) -> Result<Vec<BodyPosition>, AstroError> {
    let bodies = astro_calc_core::parse_body_list(BODY_LIST)
        .map_err(|e| AstroError::Ephemeris(e.to_string()))?;
    let mut out = Vec::with_capacity(bodies.len());
    for body in bodies {
        let (longitude, latitude, speed) = body_vector(eph, body, jd, geo)?;
        out.push(BodyPosition {
            body: body_name(body),
            longitude,
            latitude,
            speed,
            retrograde: speed < 0.0,
            sign: sign_name(longitude).to_string(),
            degree_in_sign: degree_in_sign(longitude),
            house: house_of(longitude),
            nakshatra: None,
        });
    }
    Ok(out)
}

pub fn body_name(body: Body) -> String {
    match body {
        Body::TrueNode => "Rahu".to_string(),
        Body::SouthNode => "Ketu".to_string(),
        other => other.name().unwrap_or("Unknown").to_string(),
    }
}

pub fn cusps(cusps: &[f64; 12]) -> Vec<Cusp> {
    cusps
        .iter()
        .enumerate()
        .map(|(index, lng)| Cusp {
            house: index as u8 + 1,
            longitude: *lng,
            sign: sign_name(*lng).to_string(),
        })
        .collect()
}

pub fn all_aspects(positions: &[BodyPosition]) -> Vec<Aspect> {
    let mut out = Vec::new();
    for i in 0..positions.len() {
        for j in (i + 1)..positions.len() {
            if let Some(aspect) = aspects::between(
                &positions[i].body,
                &positions[j].body,
                positions[i].longitude,
                positions[j].longitude,
            ) {
                out.push(aspect);
            }
        }
    }
    out.sort_by(|a, b| a.orb.total_cmp(&b.orb));
    out
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LunarPhase {
    pub name: String,
    pub angle: f64,
    pub illumination: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Dignity {
    pub body: String,
    pub sign: String,
    pub ruler: String,
    pub status: String,
    pub score: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChartPattern {
    pub kind: String,
    pub bodies: Vec<String>,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FixedStarHit {
    pub star: String,
    pub body: String,
    pub orb: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WesternDetails {
    pub sect: String,
    pub lunar_phase: LunarPhase,
    pub dignities: Vec<Dignity>,
    pub patterns: Vec<ChartPattern>,
    pub fixed_stars: Vec<FixedStarHit>,
}

const RULERS: [&str; 12] = [
    "Mars", "Venus", "Mercury", "Moon", "Sun", "Mercury", "Venus", "Mars", "Jupiter", "Saturn",
    "Saturn", "Jupiter",
];

const EXALTATIONS: [Option<&str>; 12] = [
    Some("Sun"),
    Some("Moon"),
    None,
    Some("Jupiter"),
    None,
    Some("Mercury"),
    Some("Saturn"),
    None,
    Some("Mars"),
    None,
    None,
    Some("Venus"),
];

fn phase_name(angle: f64) -> &'static str {
    match (angle / 45.0).floor() as u8 {
        0 => "New Moon",
        1 => "Waxing Crescent",
        2 => "First Quarter",
        3 => "Waxing Gibbous",
        4 => "Full Moon",
        5 => "Waning Gibbous",
        6 => "Last Quarter",
        _ => "Waning Crescent",
    }
}

pub fn lunar_phase(sun: f64, moon: f64) -> LunarPhase {
    let angle = norm360(moon - sun);
    let illumination = (1.0 - angle.to_radians().cos()) * 50.0;
    LunarPhase {
        name: phase_name(angle).to_string(),
        angle,
        illumination,
    }
}

pub fn dignities(positions: &[BodyPosition]) -> Vec<Dignity> {
    let mut out = Vec::new();
    for position in positions {
        if matches!(position.body.as_str(), "Rahu" | "Ketu") {
            continue;
        }
        let index = sign_index(position.longitude);
        let opposite = (index + 6) % 12;
        let ruler = RULERS[index];
        let status = if position.body == ruler {
            "domicile"
        } else if position.body == RULERS[opposite] {
            "detriment"
        } else if EXALTATIONS[index] == Some(position.body.as_str()) {
            "exaltation"
        } else if EXALTATIONS[opposite] == Some(position.body.as_str()) {
            "fall"
        } else {
            "peregrine"
        };
        let score = match status {
            "domicile" => 5,
            "exaltation" => 4,
            "detriment" => -5,
            "fall" => -4,
            _ => 0,
        };
        out.push(Dignity {
            body: position.body.clone(),
            sign: position.sign.clone(),
            ruler: ruler.to_string(),
            status: status.to_string(),
            score,
        });
    }
    out
}

fn has_aspect(aspects: &[Aspect], a: &str, b: &str, kind: crate::aspects::AspectKind) -> bool {
    aspects.iter().any(|aspect| {
        ((aspect.a == a && aspect.b == b) || (aspect.a == b && aspect.b == a))
            && aspect.kind == kind
    })
}

pub fn patterns(positions: &[BodyPosition], aspects: &[Aspect]) -> Vec<ChartPattern> {
    let mut out = Vec::new();
    let bodies: Vec<&BodyPosition> = positions
        .iter()
        .filter(|position| !matches!(position.body.as_str(), "Rahu" | "Ketu"))
        .collect();

    let mut by_sign: std::collections::BTreeMap<&str, Vec<String>> =
        std::collections::BTreeMap::new();
    for position in &bodies {
        by_sign
            .entry(position.sign.as_str())
            .or_default()
            .push(position.body.clone());
    }
    for (sign, group) in by_sign {
        if group.len() >= 3 {
            out.push(ChartPattern {
                kind: "stellium".into(),
                bodies: group.clone(),
                description: format!("{} planets in {}", group.len(), sign),
            });
        }
    }

    for i in 0..bodies.len() {
        for j in (i + 1)..bodies.len() {
            for k in (j + 1)..bodies.len() {
                let (a, b, c) = (&bodies[i], &bodies[j], &bodies[k]);
                if has_aspect(aspects, &a.body, &b.body, crate::aspects::AspectKind::Trine)
                    && has_aspect(aspects, &b.body, &c.body, crate::aspects::AspectKind::Trine)
                    && has_aspect(aspects, &a.body, &c.body, crate::aspects::AspectKind::Trine)
                {
                    out.push(ChartPattern {
                        kind: "grand_trine".into(),
                        bodies: vec![a.body.clone(), b.body.clone(), c.body.clone()],
                        description: "Three planets in mutual trine".into(),
                    });
                }
            }
        }
    }

    for first in &bodies {
        for second in &bodies {
            if first.body >= second.body {
                continue;
            }
            if !has_aspect(
                aspects,
                &first.body,
                &second.body,
                crate::aspects::AspectKind::Opposition,
            ) {
                continue;
            }
            for third in &bodies {
                if third.body == first.body || third.body == second.body {
                    continue;
                }
                if has_aspect(
                    aspects,
                    &first.body,
                    &third.body,
                    crate::aspects::AspectKind::Square,
                ) && has_aspect(
                    aspects,
                    &second.body,
                    &third.body,
                    crate::aspects::AspectKind::Square,
                ) {
                    out.push(ChartPattern {
                        kind: "t_square".into(),
                        bodies: vec![first.body.clone(), second.body.clone(), third.body.clone()],
                        description: "Opposition focused through a square".into(),
                    });
                }
            }
        }
    }

    out.truncate(20);
    out
}

pub fn fixed_stars(
    eph: &Ephemeris,
    jd: JdUt,
    geo: GeoPos,
    positions: &[BodyPosition],
) -> Result<Vec<FixedStarHit>, AstroError> {
    let names = [
        "Regulus",
        "Spica",
        "Aldebaran",
        "Antares",
        "Fomalhaut",
        "Algol",
        "Sirius",
        "Vega",
    ];
    let mut out = Vec::new();
    for name in names {
        let Some(star) = star_by_name(name) else {
            continue;
        };
        let (longitude, _, _) = body_vector(eph, star.body(), jd, geo)?;
        for position in positions {
            if matches!(position.body.as_str(), "Rahu" | "Ketu") {
                continue;
            }
            let orb = signed_delta(position.longitude, longitude).abs();
            if orb <= 1.0 {
                out.push(FixedStarHit {
                    star: name.to_string(),
                    body: position.body.clone(),
                    orb,
                });
            }
        }
    }
    out.sort_by(|a, b| a.orb.total_cmp(&b.orb));
    Ok(out)
}

pub fn details(
    eph: &Ephemeris,
    jd: JdUt,
    geo: GeoPos,
    positions: &[BodyPosition],
    aspects: &[Aspect],
    include_stars: bool,
) -> Result<WesternDetails, AstroError> {
    let sun = positions
        .iter()
        .find(|p| p.body == "Sun")
        .map(|p| p.longitude)
        .unwrap_or(0.0);
    let moon = positions
        .iter()
        .find(|p| p.body == "Moon")
        .map(|p| p.longitude)
        .unwrap_or(0.0);
    let sect = positions
        .iter()
        .find(|p| p.body == "Sun")
        .map(|p| if p.house >= 7 { "day" } else { "night" })
        .unwrap_or("unknown");
    Ok(WesternDetails {
        sect: sect.to_string(),
        lunar_phase: lunar_phase(sun, moon),
        dignities: dignities(positions),
        patterns: patterns(positions, aspects),
        fixed_stars: if include_stars {
            fixed_stars(eph, jd, geo, positions)?
        } else {
            Vec::new()
        },
    })
}
