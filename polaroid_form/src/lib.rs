//! A form as data, made from a schema and a value; and how a number is read and written.

mod choice;
mod control;
mod field;
mod fields;
mod number;
mod schema;

pub use self::choice::picked;
pub use self::field::{Choice, Control, Field, Format, Stands};
pub use self::fields::fields;
pub use self::number::{Bound, Number, nudged, read, slid};
