//! What happens to the editor.

use std::path::PathBuf;
use std::time::Duration;

use iced::Point;
use polaroid_core::{FrameId, Name};
use polaroid_edit::Edit;
use polaroid_iced::View;
use polaroid_work::{self as work, Answer};

use super::Mode;
use crate::canvas::BOARD;
use crate::canvas::menu::{self, Pick};
use crate::told::Loaded;
use crate::{Canvas, Command, Key, Lies, Picture, card, carry, clipboard, glass, sidebar, tags};

/// What happens to the editor: an answer, an edit, a command, or what else a person does.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// A worker answered, or is lost and why: it could not be started, or its answers ended.
    Told(Result<Answer, String>),
    /// A worker drew this picture, and the window loaded its pixels before it told.
    Drawn(Box<work::Picture>, Loaded),
    /// A person changed the file.
    Edit(Edit),
    /// Something happened on the card of this key.
    Card(Key, card::Message),
    /// Something happened to tags, where no card and no entry of the sidebar tells it.
    Tags(tags::Message),
    /// Something happened to the glass.
    Glass(glass::Message),
    /// Something happened in the sidebar.
    Sidebar(sidebar::Message),
    /// The right button was pressed at this point of the window, before what lies there hears it.
    Aimed(Point),
    /// Something happened to the menu of the canvas.
    Menu(menu::Message),
    /// The canvas shows this from now.
    Show(Canvas),
    /// The first card rested on the second, which is of its kind, and was let go there.
    Stack(Key, Key),
    /// These cards and chips are the selected ones now.
    Selected(Vec<Lies>),
    /// Something happened to what the cursor carries.
    Carry(carry::Message),
    /// The cursor came onto the chip of this name, or left the one it was on.
    Peek(Option<Name>),
    /// The canvas is panned and zoomed to this.
    View(View),
    /// This mode was chosen on the switch of the bar.
    Mode(Mode),
    /// A person told the editor to do this, by a button or by its shortcut.
    Command(Command),
    /// The button of the mouse was pressed, or Enter, wherever in the window.
    Pressed,
    /// Escape was pressed, or a press fell beside what lies open: that closes, and what is
    /// carried goes back.
    Back,
    /// The file picked to load, or none: it is opened in place of this one.
    Loaded(Option<PathBuf>),
    /// Where a file with no place is to be written, or nowhere.
    Named(Option<PathBuf>),
    /// A person's word on this plugin, to load it or not, was written, or why it could not be.
    Trusted(String, bool, Result<(), String>),
    /// Something happened to the clipboard, where the sidebar does not tell it.
    Clipboard(clipboard::Message),
    /// Delay's wait was dragged this many steps longer, or shorter where they are under none.
    Wait(i32),
    /// Delay waited for the file of this revision.
    Waited(u64),
    /// The gallery of this frame, which plays, showed this row for its time.
    Stepped(FrameId, usize),
    /// The Typst of a note's sheet was set as this picture, or Typst refuses it and why.
    Sheet(String, Result<Picture, String>),
    /// The figure of a gallery was written where a person said, or why it could not be.
    Saved(Result<(), String>),
}

impl Message {
    /// Returns the command it tells, by a shortcut, by a button or by a line of the menu.
    pub fn command(&self) -> Option<Command> {
        match self {
            Message::Command(command)
            | Message::Menu(menu::Message::Pick(Pick::Command(command))) => Some(*command),
            _ => None,
        }
    }

    /// Returns the widget that is to have the focus once the editor took it in, if one is: the
    /// name of a copy that is kept, the field of the picker of tags that opens, and the board,
    /// which is no field, as a menu opens over the window and as a tag that is renamed goes to
    /// another line.
    pub fn focuses(&self) -> Option<&'static str> {
        match self {
            Message::Sidebar(sidebar::Message::Keep(_)) => Some(sidebar::NAME),
            Message::Card(_, card::Message::Tag) => Some(tags::NEW),
            Message::Tags(told) | Message::Sidebar(sidebar::Message::Tags(told)) => match told {
                tags::Message::Pick(_) => Some(tags::NEW),
                tags::Message::Renamed => Some(BOARD),
                _ => None,
            },
            Message::Menu(menu::Message::At(_)) | Message::Glass(glass::Message::Open) => {
                Some(BOARD)
            }
            _ => None,
        }
    }
}

/// Delay's wait at every start, the least and the most it is dragged to, and a step of the drag.
pub(super) const DELAY: Duration = Duration::from_secs(3);
pub(super) const LEAST: Duration = Duration::from_millis(500);
pub(super) const MOST: Duration = Duration::from_secs(60);
pub(super) const STEP: Duration = Duration::from_millis(100);

/// What is said at the foot once a Run was stopped.
pub(super) const STOPPED: &str = "The Run was stopped, and what the runner held is gone.";

/// What is said at the foot once the plugins are others than those of the last Run.
pub(super) const CHANGED: &str = "The plugins have changed, and what the runner held is gone.";

/// What is said at the foot once a Run found nothing to collect and nothing to write.
pub(super) const NOTHING: &str = "There is nothing to run: no frame is kept and no node writes, or \
                                  each is stopped, not enabled or waiting for a wire.";
