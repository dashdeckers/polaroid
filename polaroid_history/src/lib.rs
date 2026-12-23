//! The history of a pipeline file: checkpoints with messages, branches and labels, beside it.

mod file;
mod history;
mod store;

pub use self::history::History;
pub use self::store::{Checkpoint, Id};
