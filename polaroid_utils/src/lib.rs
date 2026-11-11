//! Kernels over list columns, for polaroid and for Polars elsewhere: statistics, signals, runs.

mod agg_lists;
mod agg_slices;
mod apply_butterworth;
mod apply_fft;
mod apply_interp;
mod container;
mod cum_agg_runs;
mod kernel;
mod output;
mod range;
mod rows;
mod statistic;
mod transform;
mod zip_binary;

pub use agg_lists::AggLists;
pub use agg_slices::AggSlices;
pub use apply_butterworth::ApplyButterworth;
pub use apply_fft::{ApplyFft, Scaling, Window};
pub use apply_interp::ApplyInterp;
pub use cum_agg_runs::{CumAggRuns, Outside};
pub use kernel::{Kernel, Kind};
pub use range::{Bound, Range};
pub use statistic::{Aggregation, Empty};
pub use zip_binary::{Op, ZipBinary};
