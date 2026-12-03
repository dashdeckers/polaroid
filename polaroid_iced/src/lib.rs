//! The window's toolkit: a theme and widgets that know of iced alone, and nothing of pipelines.

mod board;
pub mod theme;

pub use board::{Board, Card, View, board, card};
