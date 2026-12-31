//! Finds plugins, decides by the rule of trust which load, loads them, and calls their kernels.

mod beside;
mod exports;
mod find;
mod groups;
mod kernel;
mod kernels;
mod load;
mod plugin;
mod plugins;

pub use beside::{Unallowable, beside, directory, trusted};
pub use find::find;
pub use kernel::Kernel;
pub use kernels::kernels;
pub use load::Loaded;
pub use plugin::{Found, Plugin, Refused};
pub use plugins::{Load, Plugins, plugins};
