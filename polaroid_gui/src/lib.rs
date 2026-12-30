//! The window of the editor: what it holds of a pipeline file, and what it shows of it.

mod canvas;
pub mod card;
pub mod carry;
pub mod catalog;
pub mod clipboard;
mod command;
mod editor;
mod file;
pub mod glass;
mod keys;
pub mod log;
mod picture;
mod run;
pub mod sheet;
mod shown;
pub mod sidebar;
pub mod tags;
pub mod theme;
mod told;
pub mod toolbar;
mod undo;

pub use self::canvas::Lies;
pub use self::command::Command;
pub use self::editor::{Editor, Message, Mode, PACE};
pub use self::file::File;
pub use self::keys::{Key, Keys};
pub use self::log::Log;
pub use self::picture::Picture;
pub use self::run::run;
pub use self::shown::{
    Arg,
    Call,
    Canvas,
    Card,
    Chain,
    Chip,
    Chosen,
    Fold,
    Folds,
    Form,
    Gallery,
    Input,
    Line,
    Listed,
    Of,
    Output,
    Part,
    Pointed,
    Sheet,
    Shown,
    Socket,
    Status,
    Table,
    Turn,
    node,
    paths,
};
pub use self::told::{Collected, Drawn, PAGE, Told};
pub use self::undo::{Step, Undo};
