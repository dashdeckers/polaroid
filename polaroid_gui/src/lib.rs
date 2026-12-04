//! The window of the editor: what it holds of a pipeline file, and what it shows of it.

mod canvas;
mod card;
mod editor;
mod keys;
mod shown;
pub mod theme;

pub use self::editor::{Editor, Message};
pub use self::keys::{Key, Keys};
pub use self::shown::{Card, Shown, Status};
