//! The window's toolkit: a theme and widgets that know of iced alone, and nothing of pipelines.

pub mod board;
pub mod theme;

pub use board::{Board, Card, View, Wire, board, card};
