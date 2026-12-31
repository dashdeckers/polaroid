//! What the editor has the program do, done.

use iced::Task;

use super::clip::clock;
use super::note::{begun, now};
use super::{Event, Window};
use crate::editor::Deed;
use crate::file::asked;
use crate::{Message, clipboard, log};

impl Window {
    /// Does each of `deeds` in turn, writes into the log what was `said` of the message that led
    /// to them and each question they ask, and tells the editor what the clock reads.
    pub(super) fn does(
        &mut self,
        said: Vec<String>,
        deeds: Vec<Deed>,
    ) -> Task<Event> {
        let (mut lines, mut tasks) = (said, Vec::new());
        for deed in deeds {
            let told = match deed {
                Deed::Ask(ask) => {
                    lines.push(log::asked(&ask));
                    tasks.push(self.hand(ask));
                    continue;
                }
                Deed::End => {
                    self.workers
                        .truncate(1);
                    tasks.push(self.fill());
                    continue;
                }
                Deed::Begin => {
                    self.log = begun();
                    continue;
                }
                Deed::Load => Task::perform(asked(false), Message::Loaded),
                Deed::Name => Task::perform(asked(true), Message::Named),
                Deed::Stamp(is_cut) => {
                    let copy = clipboard::Message::Copy(clock(), is_cut);
                    Task::done(Message::Clipboard(copy))
                }
            };
            tasks.push(told.map(Event::Editor));
        }
        // the lines are written last, into the log that was begun meanwhile if one was
        let now = now();
        self.editor
            .clocked(now.duration_since(self.opened));
        let output = self.editor.output();
        self.log
            .write(now, lines, output.as_deref());
        Task::batch(tasks)
    }
}
