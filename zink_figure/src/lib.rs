//! The figure layer: a `Figure` of panels, marks, axes, legends and
//! colorbars. Its layout is computed from text measured with typst, and it
//! is drawn into one styled drawing list that every backend renders. SVG
//! is always available; PNG, GIF and PDF are behind their features.
#![warn(clippy::must_use_candidate, clippy::return_self_not_must_use)]
#![warn(missing_debug_implementations)]
