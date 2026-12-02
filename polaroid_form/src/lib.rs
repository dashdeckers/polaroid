//! A form as data, made from a schema and a value; and how a number is read and written.

mod number;

pub use self::number::{Bound, Number, nudged, read, slid};
