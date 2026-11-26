//! Running a checked pipeline: the only code that writes, replaces or deletes a pipeline's output.

mod door;
mod locate;
mod lock;
mod output;
mod run;
mod sources;
mod stream;
mod way;

pub use door::Mode;
pub use locate::locate;
pub use output::Output;
pub use run::{collect, collect_with, run, run_with};
