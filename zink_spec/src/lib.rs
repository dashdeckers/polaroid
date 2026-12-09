//! The plot spec: a plot as data, and its figures drawn by Zink from the rows of a Polars frame.

mod columns;
mod draw;
mod error;
mod plan;
mod spec;
mod valid;
mod value;

pub use self::draw::{draw, picture};
pub use self::error::Error;
pub use self::plan::plan;
pub use self::spec::{
    Axis,
    ColourAxis,
    Figures,
    Fillstyle,
    Fit,
    Format,
    Layer,
    Legend,
    Limit,
    Mark,
    Marker,
    Palette,
    Panel,
    Plot,
    Ramp,
    Scale,
    Share,
    Theme,
    View,
};
pub use self::valid::valid;

/// The name of the column of pictures, which no channel may take.
const PLOT: &str = "plot";

/// The name of the column of what each picture says under the cursor, which a plot may add.
const HOVER: &str = "hover";
