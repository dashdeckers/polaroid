//! SVG output: the list written as SVG elements, with ids in command
//! order. Text is written as glyph outlines, each defined once and used by
//! every run, or on request as `<text>`.
#![warn(clippy::must_use_candidate, clippy::return_self_not_must_use)]
#![warn(missing_debug_implementations)]
