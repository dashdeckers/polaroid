//! Test support shared by the test suites of `zink_d3`, `zink_figure`,
//! `zink_iced`, `zink_palette` and `zink_series`. It provides the `Obs`
//! values that d3's translated assertions and Zink's results are compared
//! as, within tolerances, fixtures' JSON read by pointer into them, pixel
//! statistics for raster comparisons, exact text snapshots, time zones from
//! jiff's bundled database, and hostile inputs for property tests. It
//! depends on no workspace crate, so every crate can use it as a
//! dev-dependency.

pub mod fixture;
pub mod hostile;
pub mod obs;
pub mod pixels;
pub mod snapshot;
mod zone;

pub use zone::zone;
