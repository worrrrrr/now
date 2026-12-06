use now_astro::{AspectKind, detect_aspect};

#[test]
fn aspect_detection_finds_conjunction_and_opposition_within_orb() {
    let conjunction = detect_aspect(10.0, 16.0).expect("conjunction within default orb");
    assert_eq!(conjunction.kind, AspectKind::Conjunction);
    let opposition = detect_aspect(0.0, 180.0).expect("opposition");
    assert_eq!(opposition.kind, AspectKind::Opposition);
    assert!((opposition.orb - 0.0).abs() < 1e-9);
}

#[test]
fn separation_wraps_across_zero_degrees() {
    let square = detect_aspect(350.0, 80.0).expect("square across zero");
    assert_eq!(square.kind, AspectKind::Square);
    assert!((square.orb - 0.0).abs() < 1e-9);
}
