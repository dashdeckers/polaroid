//! Kernels over list columns, for polaroid and for Polars elsewhere: statistics, signals, runs.

mod agg_lists;
mod agg_slices;
mod column;
mod container;
mod kernel;
mod range;
mod rows;
mod statistic;

pub use agg_lists::AggLists;
pub use agg_slices::AggSlices;
pub use kernel::{Kernel, Kind};
pub use range::{Bound, Range};
pub use statistic::{Aggregation, Empty};
