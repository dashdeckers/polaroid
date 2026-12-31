//! What the editor has the program do.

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
}
