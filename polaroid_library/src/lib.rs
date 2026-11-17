//! Finds plugins in the directories a caller names, loads one when asked, and calls its kernels.

mod exports;
mod find;
mod groups;
mod kernel;
mod kernels;
mod load;
mod plugin;

pub use find::find;
pub use kernel::Kernel;
pub use kernels::kernels;
pub use load::Loaded;
pub use plugin::{Found, Plugin, Refused};
