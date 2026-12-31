//! What the program does beside the editor, done here by hand: `tell` as `update` of
//! `polaroid_gui/src/run.rs` does it, and `give` tells the press that ends a step of undo, as
//! `pressed` of `run/listen.rs` does.

use std::fs;

use iced::advanced::widget::operation::focusable::focus;
use iced::advanced::widget::operation::text_input::select_all;
use iced::keyboard::key::Named;
use iced::keyboard::{self, Key};
use iced::{Event, mouse, window};
use iced_test::core::shell;
use polaroid_gui::card::gallery;
use polaroid_gui::{Deed, Message, card, clipboard};
use polaroid_work::Ask;

use super::{Window, worker};

impl Window {
    /// Tells the editor `message` as the program does, with what the program itself does of
    /// it: a word on a plugin is written, a copy is stamped, a figure is written, the clipboard
    /// is kept, and the runner is ended.
    pub(super) fn tell(
        &mut self,
        message: Message,
    ) {
        let said = format!("{message:?}");
        // the menu of the canvas tells nothing of its lines, so where it opened is kept
        if said.starts_with("Menu(") || said.starts_with("Aimed(") || said == "Back" {
            self.menu = said
                .starts_with("Menu(At(")
                .then_some(self.cursor);
        }
        if !(said.starts_with("Carry(Moved") || said.starts_with("Carry(Canvas(Some")) {
            self.told.push(said);
        }
        let message = match message {
            Message::Trust(plugin, library, is_allowed) => {
                let user = self
                    .user
                    .as_ref()
                    .map_err(String::clone);
                let done = user.and_then(|user| match is_allowed {
                    true => user
                        .allow(&library)
                        .map(drop),
                    false => user
                        .forget(&library)
                        .map(drop),
                });
                Message::Trusted(plugin, is_allowed, done)
            }
            message => message,
        };
        let figure = match &message {
            Message::Card(key, card::Message::Gallery(gallery::Message::Save)) => self
                .editor
                .figure(*key),
            _ => None,
        };
        let clips = match &message {
            Message::Clipboard(clip) => matches!(
                clip,
                clipboard::Message::Copy(..) | clipboard::Message::Remove(_)
            ),
            _ => false,
        };
        let focused = self
            .editor
            .focuses(&message);
        let deeds = self
            .editor
            .update(message);
        self.does(deeds);
        if let Some((name, bytes)) = figure {
            let written = fs::write(
                self.folder
                    .join(&name),
                bytes,
            )
            .map_err(|e| format!("the figure was not written: {e}"));
            self.told
                .push(format!("the figure is written as {name}"));
            self.tell(Message::Saved(written));
        }
        let unkept = match &self.user {
            Ok(user) if clips => self
                .editor
                .clipboard()
                .write(user.directory())
                .err(),
            _ => None,
        };
        if let Some(why) = unkept {
            self.tell(Message::Clipboard(clipboard::Message::Unkept(why)));
        }
        if let Some(id) = focused {
            self.with(|ui, renderer, _| {
                ui.operate(renderer, &mut focus::<()>(id.clone()));
                ui.operate(renderer, &mut select_all::<()>(id));
            });
        }
    }

    /// Does `deeds` as the program does them, and hands the worker the questions among them.
    pub(super) fn does(
        &mut self,
        deeds: Vec<Deed>,
    ) {
        if deeds.contains(&Deed::End) {
            // the runner's process is ended with all it was asked, and a new one opens the file
            self.worker = worker(&self.user);
            self.asked
                .retain(|ask| matches!(ask, Ask::Check { .. }));
            self.asked
                .push_front(self.editor.opens());
            self.told
                .push("the runner is ended, and a new one is started".to_owned());
        }
        let asks = deeds
            .iter()
            .filter_map(|deed| match deed {
                Deed::Ask(ask) => Some(ask.clone()),
                _ => None,
            });
        self.answer(asks.collect());
        for deed in deeds {
            match deed {
                Deed::Stamp(is_cut) => {
                    let clock = jiff::Zoned::now()
                        .strftime("%Y-%m-%d %H:%M:%S")
                        .to_string();
                    self.tell(Message::Clipboard(clipboard::Message::Copy(clock, is_cut)));
                }
                // no log is kept here, and a story tells the file that a person names
                Deed::Ask(_) | Deed::End | Deed::Begin | Deed::Load | Deed::Name => {}
            }
        }
    }

    /// Gives `events` to the window, and the editor what its widgets and its keys tell of them.
    pub(super) fn give(
        &mut self,
        events: &[Event],
    ) -> bool {
        let mut bus = shell::Bus::new();
        self.with(|ui, renderer, cursor| {
            ui.update(
                &window::Headless,
                &shell::Waker::noop(),
                events,
                cursor,
                renderer,
                &mut bus,
            );
        });
        let mut told: Vec<Message> = bus
            .drain()
            .map(|(message, _)| message)
            .collect();
        // what the program listens for beside its widgets
        for event in events {
            let is_end = match event {
                Event::Mouse(event) => matches!(event, mouse::Event::ButtonPressed(_)),
                Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => match key {
                    Key::Named(
                        Named::Enter
                        | Named::Tab
                        | Named::Home
                        | Named::End
                        | Named::ArrowLeft
                        | Named::ArrowRight,
                    ) => true,
                    _ => modifiers.command(),
                },
                _ => false,
            };
            if is_end {
                told.push(Message::Pressed);
            }
        }
        let is_told = !told.is_empty();
        for message in told {
            self.tell(message);
        }
        is_told
    }
}
