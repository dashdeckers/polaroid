//! Plots: the block `plot`, whose args are a plot spec and which adds a column of pictures.

mod block;
mod draw;
mod image;
mod shapes;
mod spec;
mod valid;
mod value;

use polaroid_core::registry::{Entry, block};

pub use self::draw::draw;
pub use self::image::image;
pub use self::spec::{
    Axis,
    Cells,
    Dots,
    Figures,
    Fit,
    Format,
    Layer,
    Legend,
    Line,
    Palette,
    Plot,
    Ramp,
    Rect,
    RuleX,
    RuleY,
    Scale,
    Theme,
};
pub use self::value::Value;

/// Returns the entry of the block `plot`, for `Registry::new` beside the built-ins.
pub fn blocks() -> Vec<Entry> {
    vec![block::<Plot, _, _>("plot")]
}
