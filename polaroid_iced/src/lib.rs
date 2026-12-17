//! The window's toolkit: a theme and widgets that know of iced alone, and nothing of pipelines.

mod apart;
pub mod board;
mod either;
mod field;
mod hint;
mod hold;
mod icon;
mod leave;
mod measure;
mod menu;
mod notch;
mod pointing;
mod roomy;
mod scrub;
mod sign;
mod split;
mod switch;
pub mod table;
pub mod theme;

pub use apart::{Apart, apart};
pub use board::{Board, Card, View, Wire, board, card};
pub use either::{Either, either};
pub use field::{field, fitted, fitted_pick, pick, typed_pick, word};
pub use hint::{Help, told};
pub use hold::{Hold, hold};
pub use icon::{Icon, icon};
pub use leave::{Leave, leave};
pub use measure::width_of;
pub use menu::{Item, Menu, menu};
pub use notch::{Notch, notch};
pub use pointing::{Pointing, pointing};
pub use scrub::{Scrub, scrub};
pub use sign::{Sign, grip, large, signed};
pub use split::{Split, split};
pub use switch::{Switch, switch};
pub use table::{Asked, Heading, Table, table};
