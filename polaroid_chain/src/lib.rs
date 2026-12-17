//! An expression as a chain of calls: read, written on one line, and changed call by call.

mod call;
mod fits;
mod links;
mod text;

pub use self::call::{called, removed, replaced};
pub use self::fits::{before, fits, label, namespaces};
pub use self::links::{Link, links};
pub use self::text::{arguments, literal_of, on_line, tag, text, typed};
