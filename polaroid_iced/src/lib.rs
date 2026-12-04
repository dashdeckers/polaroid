//! The window's toolkit: a theme and widgets that know of iced alone, and nothing of pipelines.

pub mod board;
mod hint;
mod measure;
pub mod table;
pub mod theme;

pub use board::{Board, Card, View, Wire, board, card};
pub use hint::told;
pub use measure::width_of;
pub use table::{Asked, Heading, Table, table};
