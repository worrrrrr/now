//! Low-precision Pluto fallback for the analytic ephemeris.
//!
//! The analytic series in astro-calc-core covers the Sun, Moon and planets through
//! Neptune. When no JPL SPK file is installed, Pluto is approximated with the
//! published mean-element series (Paul Schlyter, "Computing planetary positions"),
//! accurate to roughly one arcminute across 1800-2100 - well inside the 5.625 degree
//! Human Design gate width. The fallback reports the same value everywhere and never
//! silently replaces a JPL result when a data file is available.

use std::f64::consts::PI;

/// Geocentric ecliptic longitude and latitude of Pluto in degrees.
pub fn geocentric(jd_ut: f64, sun_lng_deg: f64, sun_dist_au: f64) -> (f64, f64) {
    let d = jd_ut - 2_451_543.5;
    let s = (50.03 + 0.033_459_652 * d).to_radians();
    let p = (238.95 + 0.003_968_789 * d).to_radians();

    let lonecl_deg =
        238.9508 + 0.004_007_03 * d - 19.799 * p.sin() + 19.848 * p.cos() + 0.897 * (2.0 * p).sin()
            - 4.956 * (2.0 * p).cos()
            + 0.610 * (3.0 * p).sin()
            + 1.211 * (3.0 * p).cos()
            - 0.341 * (4.0 * p).sin()
            - 0.190 * (4.0 * p).cos()
            + 0.128 * (5.0 * p).sin()
            - 0.034 * (5.0 * p).cos()
            - 0.038 * (6.0 * p).sin()
            + 0.031 * (6.0 * p).cos()
            + 0.020 * (s - p).sin()
            - 0.010 * (s - p).cos();

    let latecl_deg = -3.9082 - 5.453 * p.sin() - 14.975 * p.cos()
        + 3.527 * (2.0 * p).sin()
        + 1.673 * (2.0 * p).cos()
        - 1.051 * (3.0 * p).sin()
        + 0.328 * (3.0 * p).cos()
        + 0.179 * (4.0 * p).sin()
        - 0.292 * (4.0 * p).cos()
        + 0.019 * (5.0 * p).sin()
        + 0.100 * (5.0 * p).cos()
        - 0.031 * (6.0 * p).sin()
        - 0.026 * (6.0 * p).cos()
        + 0.011 * (s - p).cos();

    let r =
        40.72 + 6.68 * p.sin() + 6.90 * p.cos() - 1.18 * (2.0 * p).sin() - 0.03 * (2.0 * p).cos()
            + 0.15 * (3.0 * p).sin()
            - 0.14 * (3.0 * p).cos();

    let lonecl = lonecl_deg.to_radians();
    let latecl = latecl_deg.to_radians();
    let ls = sun_lng_deg.to_radians();

    let x = r * lonecl.cos() * latecl.cos() + sun_dist_au * ls.cos();
    let y = r * lonecl.sin() * latecl.cos() + sun_dist_au * ls.sin();
    let z = r * latecl.sin();

    let longitude = y.atan2(x) * 180.0 / PI;
    let latitude = (z / (x * x + y * y).sqrt()).atan() * 180.0 / PI;
    (longitude.rem_euclid(360.0), latitude)
}
