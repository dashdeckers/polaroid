//! Plots: the block `plot`, whose args are a plot spec and which adds a column of pictures.

mod block;
mod draw;
mod image;
mod shapes;
mod spec;
mod valid;
mod value;

use polaroid_core::registry::{Entry, block};

pub use self::draw::{draw, picture};
pub use self::spec::Plot;

/// The name of the column of pictures, which no channel may take.
const PLOT: &str = "plot";

/// Returns the entry of the block `plot`, for `Registry::new` beside the built-ins.
pub fn blocks() -> Vec<Entry> {
    vec![block::<Plot, _, _>("plot")]
}
