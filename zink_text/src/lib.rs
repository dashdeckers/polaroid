//! Figure text through typst. Labels are written as literal spans or typst
//! markup, with explicit `\n` line breaks. typst shapes them in one
//! document per batch of new labels, a caller-owned [`Cache`] keeps them,
//! and they are placed into a drawing list as glyph runs and fills.
//! [`draw`] turns a typst snippet into a drawing of its own size.
#![warn(clippy::must_use_candidate, clippy::return_self_not_must_use)]
#![warn(missing_debug_implementations)]
