//! Color schemes. The categorical ones (d3's, seaborn's and Okabe and
//! Ito's) are `const` arrays of [`Rgb`]. Every d3-scale-chromatic
//! sequential, diverging and cyclical scheme is a plain function of `t` in
//! [0, 1], named as d3's camel case lowered to snake case
//! (`interpolateYlGnBu` is [`yl_gn_bu`]).
#![warn(clippy::must_use_candidate, clippy::return_self_not_must_use)]
#![warn(missing_debug_implementations)]
