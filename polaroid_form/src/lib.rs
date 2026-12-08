//! A form as data, made from a schema and a value; and how a number is read and written.

pub mod any;
mod choice;
mod control;
mod fault;
mod field;
mod fields;
mod hint;
mod kind;
mod number;
mod pair;
mod schema;

pub use self::choice::picked;
pub use self::fault::nearest;
pub use self::field::{Choice, Control, Field, Format, Look, Stands};
pub use self::fields::fields;
pub use self::hint::Facts;
pub use self::number::{Bound, Number, nudged, read, slid, stepped};
