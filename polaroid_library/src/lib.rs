//! Finds plugins in the directories a caller names, loads one when asked, and calls its kernels.

mod exports;
mod find;
mod kernel;
mod load;

pub use find::{Found, Plugin, Refused, find};
pub use kernel::Kernel;
pub use load::Loaded;
