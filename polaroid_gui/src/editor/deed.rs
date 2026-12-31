//! What the editor has the program do.

use std::path::PathBuf;

use iced::advanced::widget::Id;
use polaroid_work::Ask;

/// What the program does for the editor, which itself reaches no worker, no dialog and no clock.
#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    /// A worker is asked this.
    Ask(Ask),
    /// The process of the runner is ended, the one way to stop Polars and free what it holds.
    End,
    /// The log of a session with another file is begun.
    Begin,
    /// A person is asked which file to load, and the editor is told by `Message::Loaded`.
    Load,
    /// A person is asked where to write a file with no place: `Message::Named` tells.
    Name,
    /// The clock is read for a copy of the selected cards, a cut where true, and the editor is
    /// told what it read with the copy it is to make.
    Stamp(bool),
    /// The widget of this id is given the focus, and what it holds is selected whole.
    Focus(Id),
    /// This text is handed to the system's clipboard.
    Hand(String),
    /// The clipboard is written to its file, and the editor is told if it could not be.
    Keep,
    /// A person is asked where the figure of this name goes, and these bytes are written there:
    /// `Message::Saved` tells.
    Write(String, Vec<u8>),
    /// A person's word on this plugin, whose library this is, is written: to load it where true,
    /// or to forget it. `Message::Trusted` tells.
    Trust(String, PathBuf, bool),
    /// The sheet of a note is set of this Typst: `Message::Sheet` tells.
    Set(String),
}
