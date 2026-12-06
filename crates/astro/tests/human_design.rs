use now_astro::{GatePosition, degree_to_gate};

#[test]
fn gate_wheel_maps_302_degrees_to_gate_41_and_advances_every_5_625_degrees() {
    let start = degree_to_gate(302.0);
    assert_eq!(start.gate, 41);
    assert_eq!(start.line, 1);
    let next = degree_to_gate(302.0 + 5.625);
    assert_eq!(next.gate, 19);
    let edge = degree_to_gate(301.9);
    assert_eq!(edge.gate, 60);
    assert_eq!(degree_to_gate(0.0).gate, 25); // 0 Aries is 58 degrees after the wheel start
}

#[test]
fn gate_position_exposes_line_color_tone_and_base() {
    let g: GatePosition = degree_to_gate(302.0 + 0.9375 * 2.0 + 0.1);
    assert_eq!(g.line, 3);
    assert!((1..=6).contains(&g.color));
    assert!((1..=6).contains(&g.tone));
    assert!((1..=5).contains(&g.base));
}
