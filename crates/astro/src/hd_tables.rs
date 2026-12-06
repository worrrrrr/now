//! Human Design wheel and center tables.
//!
//! Gate order and wheel start follow the published 64-gate wheel: Gate 41 begins at
//! 2 degrees Aquarius (302 degrees tropical longitude) and each gate spans 5.625 degrees.
//! Channel and center assignments are the standard 36-channel bodygraph.

pub const WHEEL_START_DEGREE: f64 = 302.0;
pub const GATE_SIZE_DEG: f64 = 5.625;
pub const LINE_SIZE_DEG: f64 = 0.9375;

pub const GATE_ORDER: [u8; 64] = [
    41, 19, 13, 49, 30, 55, 37, 63, 22, 36, 25, 17, 21, 51, 42, 3, 27, 24, 2, 23, 8, 20, 16, 35,
    45, 12, 15, 52, 39, 53, 62, 56, 31, 33, 7, 4, 29, 59, 40, 64, 47, 6, 46, 18, 48, 57, 32, 50,
    28, 44, 1, 43, 14, 34, 9, 5, 26, 11, 10, 58, 38, 54, 61, 60,
];

pub const CHANNELS: [(u8, u8); 36] = [
    (1, 8),
    (2, 14),
    (3, 60),
    (4, 63),
    (5, 15),
    (6, 59),
    (7, 31),
    (9, 52),
    (10, 20),
    (10, 34),
    (10, 57),
    (11, 56),
    (12, 22),
    (13, 33),
    (16, 48),
    (17, 62),
    (18, 58),
    (19, 49),
    (20, 34),
    (20, 57),
    (21, 45),
    (23, 43),
    (24, 61),
    (25, 51),
    (26, 44),
    (27, 50),
    (28, 38),
    (29, 46),
    (30, 41),
    (32, 54),
    (34, 57),
    (35, 36),
    (37, 40),
    (39, 55),
    (42, 53),
    (47, 64),
];

pub const CENTERS: [(&str, &[u8]); 9] = [
    ("Head", &[64, 61, 63]),
    ("Ajna", &[47, 24, 4, 17, 43, 11]),
    ("Throat", &[62, 23, 56, 35, 12, 45, 33, 8, 31, 20, 16]),
    ("G", &[1, 13, 25, 46, 2, 15, 10, 7]),
    ("Heart", &[21, 40, 26, 51]),
    ("Sacral", &[34, 5, 14, 29, 59, 9, 3, 42, 27]),
    ("Solar Plexus", &[6, 37, 22, 36, 30, 55, 49]),
    ("Spleen", &[48, 57, 44, 50, 32, 28, 18]),
    ("Root", &[53, 60, 52, 19, 39, 41, 58, 38, 54]),
];

pub fn center_of(gate: u8) -> Option<&'static str> {
    CENTERS
        .iter()
        .find(|(_, gates)| gates.contains(&gate))
        .map(|(name, _)| *name)
}
