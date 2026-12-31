//! What the editor has the program do, done.

use iced::Task;
use iced::widget::operation::focus;
use iced::widget::operation::text_input::select_all;

use super::clip::clock;
use super::figure::saved;
use super::note::{begun, now};
use super::sheet::set;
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
                Deed::Focus(id) => focus(id.clone()).chain(select_all(id)),
                Deed::Hand(text) => iced::clipboard::write(text).discard(),
                Deed::Keep => {
                    let clipboard = self
                        .editor
                        .clipboard();
                    let written = self
                        .user
                        .as_ref()
                        .map_err(String::clone)
                        .and_then(|user| clipboard.write(user.directory()));
                    let Err(why) = written else {
                        continue;
                    };
                    Task::done(Message::Clipboard(clipboard::Message::Unkept(why)))
                }
                Deed::Write(name, bytes) => Task::perform(saved((name, bytes)), Message::Saved),
                Deed::Trust(plugin, library, is_allowed) => {
                    let user = self
                        .user
                        .as_ref()
                        .map_err(String::clone);
                    let written = user.and_then(|user| match is_allowed {
                        true => user
                            .allow(&library)
                            .map(drop),
                        false => user
                            .forget(&library)
                            .map(drop),
                    });
                    Task::done(Message::Trusted(plugin, is_allowed, written))
                }
                Deed::Set(markup) => {
                    Task::perform(set(markup), |(markup, set)| Message::Sheet(markup, set))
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
