//! What the program does beside the editor, done here by hand: `tell` as `update` of
//! `polaroid_gui/src/run.rs` does it, and `give` as `pressed` of `run/listen.rs` hears the keys.

use std::fs;

use iced::advanced::widget::operation::focusable::focus;
use iced::keyboard::key::Named;
use iced::keyboard::{self, Key};
use iced::{Event, event, mouse, window};
use iced_test::core::shell;
use polaroid_gui::card::gallery;
use polaroid_gui::{Command, Message, card, carry, clipboard, sidebar};
use polaroid_iced::board::fit;
use polaroid_work::Ask;

use super::{Window, worker};

impl Window {
    /// Tells the editor `message` as the program does, with what the program itself does of
    /// it: a word on a plugin is written, a copy is stamped, a figure is written, the clipboard
    /// is kept, the runner is ended, and the canvas is fitted.
    pub(super) fn tell(
        &mut self,
        message: Message,
    ) {
        let said = format!("{message:?}");
        if let Message::View(view) = &message {
            self.view = *view;
        }
        // the menu of the canvas tells nothing of its lines, so where it opened is kept
        if said.starts_with("Menu(") {
            self.menu = said
                .starts_with("Menu(At(Some")
                .then_some(self.cursor);
        }
        if !(said.starts_with("Carry(Moved") || said.starts_with("Carry(Canvas(Some")) {
            self.told.push(said);
        }
        let message = match message {
            Message::Sidebar(sidebar::Message::Trust(plugin, library, is_allowed)) => {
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
        let copy = match message.command() {
            Some(command @ (Command::Copy | Command::Cut))
                if self
                    .editor
                    .takes(command) =>
            {
                let clock = jiff::Zoned::now()
                    .strftime("%Y-%m-%d %H:%M:%S")
                    .to_string();
                Some(clipboard::Message::Copy(clock, command == Command::Cut))
            }
            _ => None,
        };
        let figure = match &message {
            Message::Card(key, card::Message::Gallery(gallery::Message::Save)) => self
                .editor
                .figure(*key),
            _ => None,
        };
        let clips = match &message {
            Message::Clipboard(clip) | Message::Sidebar(sidebar::Message::Clip(clip)) => matches!(
                clip,
                clipboard::Message::Copy(..)
                    | clipboard::Message::Remove(_)
                    | clipboard::Message::Empty
            ),
            _ => false,
        };
        let names = matches!(message, Message::Sidebar(sidebar::Message::Keep(_)));
        let ends = self
            .editor
            .ends(&message);
        let is_fit = message == Message::Command(Command::Fit);
        let is_other = matches!(message, Message::Command(Command::New) | Message::Loaded(_));
        let asks = self
            .editor
            .update(message);
        let is_other = is_other && !asks.is_empty();
        if ends {
            // the runner's process is ended with all it was asked, and a new one opens the file
            self.worker = worker(&self.user);
            self.asked
                .retain(|ask| matches!(ask, Ask::Check { .. }));
            self.asked
                .push_front(self.editor.opens());
            self.told
                .push("the runner is ended, and a new one is started".to_owned());
        }
        self.answer(asks);
        if is_other || is_fit {
            self.with(|ui, renderer, _| ui.operate(renderer, &mut fit::<()>("canvas")));
        }
        if let Some(copy) = copy {
            self.tell(Message::Clipboard(copy));
        }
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
        if names {
            self.with(|ui, renderer, _| {
                ui.operate(renderer, &mut focus::<()>(sidebar::NAME.into()))
            });
        }
    }

    /// Gives `events` to the window, and the editor what its widgets and its keys tell of them.
    pub(super) fn give(
        &mut self,
        events: &[Event],
    ) -> bool {
        let mut bus = shell::Bus::new();
        let statuses = self.with(|ui, renderer, cursor| {
            ui.update(
                &window::Headless,
                &shell::Waker::noop(),
                events,
                cursor,
                renderer,
                &mut bus,
            )
            .1
        });
        let mut told: Vec<Message> = bus
            .drain()
            .map(|(message, _)| message)
            .collect();
        // what the program listens for beside its widgets
        for (event, status) in events
            .iter()
            .zip(statuses)
        {
            match event {
                Event::Keyboard(keyboard::Event::ModifiersChanged(held)) => {
                    told.push(Message::Carry(carry::Message::Copies(held.alt())));
                }
                Event::Window(window::Event::Unfocused)
                | Event::Keyboard(keyboard::Event::KeyPressed {
                    key: Key::Named(Named::Escape),
                    ..
                }) => told.push(Message::Carry(carry::Message::Back)),
                Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Keyboard(keyboard::Event::KeyPressed {
                    key: Key::Named(Named::Enter),
                    ..
                }) => told.push(Message::Pressed),
                Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                    if status == event::Status::Ignored =>
                {
                    told.extend(Command::of(key, *modifiers).map(Message::Command));
                }
                _ => {}
            }
        }
        let is_told = !told.is_empty();
        for message in told {
            self.tell(message);
        }
        is_told
    }
}
