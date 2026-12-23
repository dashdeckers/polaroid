//! The clipboard as the program keeps it: read from its file, written there, and a copy handed
//! to the system's clipboard, as are the cells copied of a table.

use iced::Task;
use iced::widget::operation::focus;
use iced::widget::operation::text_input::select_all;
use jiff::Zoned;
use polaroid_work::Answer;

use super::{Event, Window};
use crate::clipboard::{self, Clipboard};
use crate::{Command, Message, history, sidebar};

/// Returns what the system's clock reads, which an entry of the clipboard and a checkpoint say.
#[expect(
    clippy::disallowed_methods,
    reason = "the program reads the clock: a copied entry and a checkpoint say when they were made"
)]
pub(super) fn clock() -> String {
    Zoned::now()
        .strftime("%Y-%m-%d %H:%M:%S")
        .to_string()
}

/// Checks whether `message` changes what the clipboard holds: true by a copy, false by an
/// entry that goes, and none where it holds what it held.
pub(super) fn clips(message: &Message) -> Option<bool> {
    let (Message::Clipboard(clip) | Message::Sidebar(sidebar::Message::Clip(clip))) = message
    else {
        return None;
    };
    match clip {
        clipboard::Message::Copy(..) => Some(true),
        clipboard::Message::Remove(_) | clipboard::Message::Empty => Some(false),
        _ => None,
    }
}

/// Hands the cells that a worker copied of a table to the system's clipboard, as text.
pub(super) fn cells(message: &Message) -> Task<Event> {
    match message {
        Message::Told(Ok(Answer::Copied(text))) => iced::clipboard::write(text.clone()).discard(),
        _ => Task::none(),
    }
}

/// Gives the focus to the field that `message` opens, to name something or to say what changed.
pub(super) fn named(message: &Message) -> Task<Event> {
    match message {
        Message::Sidebar(sidebar::Message::Keep(_)) => focus(sidebar::NAME),
        // what is typed takes the place of the name that was
        Message::History(history::Message::Ask(Some(_))) => {
            focus(history::NAME).chain(select_all(history::NAME))
        }
        Message::Command(Command::History) => focus(history::MESSAGE),
        _ => Task::none(),
    }
}

impl Window {
    /// Tells the editor what the file of the clipboard holds, as the window opens.
    pub(super) fn read(&mut self) {
        let Ok(user) = &self.user else {
            return;
        };
        let read = match Clipboard::read(user.directory()) {
            Ok(entries) => clipboard::Message::Read(entries),
            Err(why) => clipboard::Message::Unkept(why),
        };
        self.editor
            .update(Message::Clipboard(read));
    }

    /// Writes the clipboard to its file, and what was copied last to the system's clipboard as
    /// text where `is_copy`; the editor is told if the file could not be written.
    pub(super) fn keep(
        &self,
        is_copy: bool,
    ) -> Task<Event> {
        let clipboard = self
            .editor
            .clipboard();
        let written = self
            .user
            .as_ref()
            .map_err(String::clone)
            .and_then(|user| clipboard.write(user.directory()));
        let unkept = |why| Event::Editor(Message::Clipboard(clipboard::Message::Unkept(why)));
        let copied = clipboard
            .text()
            .filter(|_| is_copy);
        Task::batch([
            copied.map_or_else(Task::none, |text| iced::clipboard::write(text).discard()),
            written
                .err()
                .map_or_else(Task::none, |why| Task::done(unkept(why))),
        ])
    }
}
