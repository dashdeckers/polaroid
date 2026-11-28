//! JavaScript's `Math.round`, `Math.max` and `Math.min`, as d3's schemes
//! clamp with them.

/// JavaScript's `Math.round`: ties toward +∞ (`f64::round` differs at −2.5).
pub(super) fn round(x: f64) -> f64 {
    let r = x.floor();
    if x - r >= 0.5 { r + 1.0 } else { r }
}

/// JavaScript's `Math.max` of two numbers: NaN when either is, and +0
/// over −0 (`f64::max` drops a NaN).
pub(super) fn max(
    a: f64,
    b: f64,
) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == b {
        if a.is_sign_positive() { a } else { b }
    } else if a > b {
        a
    } else {
        b
    }
}

/// JavaScript's `Math.min` of two numbers: NaN when either is, and −0
/// over +0.
pub(super) fn min(
    a: f64,
    b: f64,
) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == b {
        if a.is_sign_negative() { a } else { b }
    } else if a < b {
        a
    } else {
        b
    }
}
