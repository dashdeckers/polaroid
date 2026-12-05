//! The window's toolkit: a theme and widgets that know of iced alone, and nothing of pipelines.

pub mod board;
mod field;
mod hint;
mod leave;
mod measure;
mod sign;
pub mod table;
pub mod theme;

pub use board::{Board, Card, View, Wire, board, card};
pub use field::{field, pick};
pub use hint::told;
pub use leave::{Leave, leave};
pub use measure::width_of;
pub use sign::{Sign, signed};
pub use table::{Asked, Heading, Table, table};
