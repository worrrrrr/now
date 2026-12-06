use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use astro_calc_core::{Body, CoordSystem, Ephemeris, GeoPos, JdUt, Perspective};
use serde::{Deserialize, Serialize};

use crate::error::AstroError;
use crate::hd_tables::{GATE_ORDER, GATE_SIZE_DEG, LINE_SIZE_DEG, WHEEL_START_DEGREE, center_of};
use crate::types::{BirthData, norm360, signed_delta};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GatePosition {
    pub gate: u8,
    pub line: u8,
    pub color: u8,
    pub tone: u8,
    pub base: u8,
    pub degree: f64,
}

/// Map an ecliptic longitude to the Human Design gate, line, color, tone and base.
pub fn degree_to_gate(ecliptic_deg: f64) -> GatePosition {
    let degree = norm360(ecliptic_deg);
    let offset = (degree - WHEEL_START_DEGREE).rem_euclid(360.0);
    let gate_index = ((offset / GATE_SIZE_DEG).floor() as usize).min(63);
    let within_gate = offset - gate_index as f64 * GATE_SIZE_DEG;
    let line_index = (within_gate / LINE_SIZE_DEG).floor() as u8;
    let line = (line_index + 1).min(6);
    let within_line = within_gate - line_index as f64 * LINE_SIZE_DEG;
    let color_size = LINE_SIZE_DEG / 6.0;
    let color_index = (within_line / color_size).floor() as u8;
    let color = (color_index + 1).min(6);
    let within_color = within_line - color_index as f64 * color_size;
    let tone_size = color_size / 6.0;
    let tone_index = (within_color / tone_size).floor() as u8;
    let tone = (tone_index + 1).min(6);
    let within_tone = within_color - tone_index as f64 * tone_size;
    let base_size = tone_size / 5.0;
    let base_index = (within_tone / base_size).floor() as u8;
    let base = (base_index + 1).min(5);
    GatePosition {
        gate: GATE_ORDER[gate_index],
        line,
        color,
        tone,
        base,
        degree,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Activation {
    pub planet: String,
    pub source: String,
    pub gate: u8,
    pub line: u8,
    pub color: u8,
    pub tone: u8,
    pub base: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HumanDesignChart {
    pub hd_type: String,
    pub authority: String,
    pub strategy: String,
    pub signature: String,
    pub not_self: String,
    pub definition: String,
    pub incarnation_cross: String,
    pub profile: String,
    pub activations: Vec<Activation>,
    pub channels: Vec<String>,
    pub defined_centers: Vec<String>,
    pub design_julian_day_ut: f64,
}

pub fn compute_human_design(birth: &BirthData) -> Result<HumanDesignChart, AstroError> {
    let resolved = crate::time::resolve_time(birth)?;
    let geo = GeoPos::new(birth.latitude, birth.longitude, birth.altitude_m)
        .map_err(|e| AstroError::InvalidCoordinates(e.to_string()))?;
    let eph = Ephemeris::analytic();
    let birth_jd = JdUt::from_utc(&resolved.utc);
    let sun = sun_longitude(&eph, birth_jd, geo)?;
    let design_jd = find_design_jd(&eph, geo, birth_jd, sun)?;

    let personality = longitudes(&eph, birth_jd, geo)?;
    let design = longitudes(&eph, design_jd, geo)?;

    let mut activations = Vec::with_capacity(26);
    for (planet, longitude) in &personality {
        activations.push(activation(planet, "personality", *longitude));
    }
    for (planet, longitude) in &design {
        activations.push(activation(planet, "design", *longitude));
    }

    let active_gates: HashSet<u8> = activations.iter().map(|a| a.gate).collect();
    let mut active_channels = Vec::new();
    let mut centers: BTreeSet<&'static str> = BTreeSet::new();
    let mut graph: HashMap<&'static str, Vec<&'static str>> = HashMap::new();
    for (a, b) in crate::hd_tables::CHANNELS {
        if active_gates.contains(&a) && active_gates.contains(&b) {
            active_channels.push(format!("{a}-{b}"));
            if let (Some(ca), Some(cb)) = (center_of(a), center_of(b)) {
                centers.insert(ca);
                centers.insert(cb);
                graph.entry(ca).or_default().push(cb);
                graph.entry(cb).or_default().push(ca);
            }
        }
    }

    let throat_defined = centers.contains("Throat");
    let motor_to_throat = throat_defined
        && ["Root", "Sacral", "Solar Plexus", "Heart"]
            .iter()
            .any(|motor| centers.contains(motor) && reachable(motor, "Throat", &graph));

    let hd_type = if centers.is_empty() {
        "Reflector"
    } else if centers.contains("Sacral") {
        if motor_to_throat {
            "Manifesting Generator"
        } else {
            "Generator"
        }
    } else if motor_to_throat {
        "Manifestor"
    } else {
        "Projector"
    };

    let authority = if centers.contains("Solar Plexus") {
        "Emotional"
    } else if centers.contains("Sacral") {
        "Sacral"
    } else if centers.contains("Spleen") {
        "Splenic"
    } else if centers.contains("Heart") {
        "Ego"
    } else if centers.contains("G") {
        "Self-Projected"
    } else if centers.contains("Throat") || centers.contains("Ajna") || centers.contains("Head") {
        "Mental"
    } else {
        "Lunar"
    };

    let personality_sun = activations
        .iter()
        .find(|a| a.source == "personality" && a.planet == "Sun")
        .ok_or_else(|| AstroError::Ephemeris("personality Sun missing".into()))?;
    let design_sun = activations
        .iter()
        .find(|a| a.source == "design" && a.planet == "Sun")
        .ok_or_else(|| AstroError::Ephemeris("design Sun missing".into()))?;
    let personality_earth = activations
        .iter()
        .find(|a| a.source == "personality" && a.planet == "Earth")
        .ok_or_else(|| AstroError::Ephemeris("personality Earth missing".into()))?;
    let design_earth = activations
        .iter()
        .find(|a| a.source == "design" && a.planet == "Earth")
        .ok_or_else(|| AstroError::Ephemeris("design Earth missing".into()))?;
    let (strategy, signature, not_self) = match hd_type {
        "Generator" => ("Wait to respond", "Satisfaction", "Frustration"),
        "Manifesting Generator" => (
            "Respond, then inform",
            "Satisfaction and peace",
            "Frustration and anger",
        ),
        "Projector" => ("Wait for the invitation", "Success", "Bitterness"),
        "Manifestor" => ("Inform before acting", "Peace", "Anger"),
        _ => ("Wait a lunar cycle", "Surprise", "Disappointment"),
    };

    Ok(HumanDesignChart {
        hd_type: hd_type.to_string(),
        authority: authority.to_string(),
        strategy: strategy.to_string(),
        signature: signature.to_string(),
        not_self: not_self.to_string(),
        definition: definition(&centers, &graph),
        incarnation_cross: format!(
            "{}.{}/{}.{} | {}.{}/{}.{}",
            personality_sun.gate,
            personality_sun.line,
            personality_earth.gate,
            personality_earth.line,
            design_sun.gate,
            design_sun.line,
            design_earth.gate,
            design_earth.line
        ),
        profile: format!("{}/{}", personality_sun.line, design_sun.line),
        activations,
        channels: active_channels,
        defined_centers: centers.into_iter().map(str::to_string).collect(),
        design_julian_day_ut: design_jd.value(),
    })
}

fn definition(
    centers: &BTreeSet<&'static str>,
    graph: &HashMap<&'static str, Vec<&'static str>>,
) -> String {
    if centers.is_empty() {
        return "None".into();
    }
    let mut unseen: BTreeSet<&'static str> = centers.clone();
    let mut count = 0;
    while let Some(start) = unseen.iter().next().copied() {
        count += 1;
        let mut queue = VecDeque::from([start]);
        unseen.remove(&start);
        while let Some(node) = queue.pop_front() {
            if let Some(next) = graph.get(node) {
                for neighbor in next {
                    if unseen.remove(neighbor) {
                        queue.push_back(neighbor);
                    }
                }
            }
        }
    }
    match count {
        1 => "Single".into(),
        2 => "Split".into(),
        3 => "Triple Split".into(),
        _ => "Quad Split".into(),
    }
}

fn reachable(
    from: &'static str,
    to: &'static str,
    graph: &HashMap<&'static str, Vec<&'static str>>,
) -> bool {
    let mut queue = VecDeque::from([from]);
    let mut seen = HashSet::from([from]);
    while let Some(node) = queue.pop_front() {
        if node == to {
            return true;
        }
        if let Some(next) = graph.get(node) {
            for neighbor in next {
                if seen.insert(neighbor) {
                    queue.push_back(neighbor);
                }
            }
        }
    }
    false
}

fn activation(planet: &str, source: &str, longitude: f64) -> Activation {
    let gate = degree_to_gate(longitude);
    Activation {
        planet: planet.to_string(),
        source: source.to_string(),
        gate: gate.gate,
        line: gate.line,
        color: gate.color,
        tone: gate.tone,
        base: gate.base,
    }
}

fn sun_longitude(eph: &Ephemeris, jd: JdUt, geo: GeoPos) -> Result<f64, AstroError> {
    Ok(eph
        .calc_position(
            Body::Sun,
            jd,
            geo,
            CoordSystem::Ecliptic,
            Perspective::Geocentric,
        )
        .map_err(|e| AstroError::Ephemeris(e.to_string()))?
        .lng)
}

fn find_design_jd(
    eph: &Ephemeris,
    geo: GeoPos,
    birth_jd: JdUt,
    sun_longitude_at_birth: f64,
) -> Result<JdUt, AstroError> {
    let target = norm360(sun_longitude_at_birth - 88.0);
    let mut jd = birth_jd.value() - 89.0;
    for _ in 0..20 {
        let current = sun_longitude(eph, JdUt(jd), geo)?;
        let diff = signed_delta(target, current);
        jd += diff / 0.985_647_36;
        if diff.abs() < 1e-8 {
            break;
        }
    }
    Ok(JdUt(jd))
}

fn longitudes(eph: &Ephemeris, jd: JdUt, geo: GeoPos) -> Result<Vec<(String, f64)>, AstroError> {
    let bodies = [
        Body::Sun,
        Body::Moon,
        Body::Mercury,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
        Body::Uranus,
        Body::Neptune,
        Body::Pluto,
        Body::TrueNode,
        Body::SouthNode,
    ];
    let mut values = Vec::with_capacity(bodies.len());
    for body in bodies {
        values.push(crate::western::body_vector(eph, body, jd, geo)?.0);
    }
    let find = |body: Body| {
        bodies
            .iter()
            .position(|candidate| *candidate == body)
            .map(|index| values[index])
            .ok_or_else(|| AstroError::Ephemeris(format!("missing body {body}")))
    };
    let sun = find(Body::Sun)?;
    Ok(vec![
        ("Sun".into(), sun),
        ("Earth".into(), norm360(sun + 180.0)),
        ("Moon".into(), find(Body::Moon)?),
        ("Mercury".into(), find(Body::Mercury)?),
        ("Venus".into(), find(Body::Venus)?),
        ("Mars".into(), find(Body::Mars)?),
        ("Jupiter".into(), find(Body::Jupiter)?),
        ("Saturn".into(), find(Body::Saturn)?),
        ("Uranus".into(), find(Body::Uranus)?),
        ("Neptune".into(), find(Body::Neptune)?),
        ("Pluto".into(), find(Body::Pluto)?),
        ("North Node".into(), find(Body::TrueNode)?),
        ("South Node".into(), find(Body::SouthNode)?),
    ])
}
