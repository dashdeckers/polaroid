//! What a person does at the window: the mouse, the keys, the dialogs of the system, and waiting.

use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use iced::keyboard::{self, Key, Modifiers};
use iced::mouse::{self, Button, ScrollDelta};
use iced::{Event, Point, Size, window};
use iced_test::core::SmolStr;
use polaroid_gui::{Command, Message};

use super::Window;

impl Window {
    /// Moves the cursor to `to`, in steps as a hand does.
    pub fn move_to(
        &mut self,
        to: Point,
    ) {
        let from = self.cursor;
        let steps = (from.distance(to) / 3.0)
            .ceil()
            .max(1.0) as usize;
        for step in 1..=steps {
            let part = step as f32 / steps as f32;
            self.cursor = Point::new(
                from.x + (to.x - from.x) * part,
                from.y + (to.y - from.y) * part,
            );
            let position = self.cursor;
            self.give(&[Event::Mouse(
                mouse::Event::CursorMoved { position },
            )]);
            self.give(&[Event::Window(
                window::Event::RedrawRequested(Instant::now()),
            )]);
        }
        self.settle();
    }

    /// Presses the left button where the cursor is, or lets it go.
    pub fn button(
        &mut self,
        is_pressed: bool,
    ) {
        self.is_pressed = is_pressed;
        self.event(Event::Mouse(match is_pressed {
            true => mouse::Event::ButtonPressed(Button::Left),
            false => mouse::Event::ButtonReleased(Button::Left),
        }));
    }

    /// Presses the right button of the mouse, or lets it go.
    pub fn event_right(
        &mut self,
        is_pressed: bool,
    ) {
        self.event(Event::Mouse(match is_pressed {
            true => mouse::Event::ButtonPressed(Button::Right),
            false => mouse::Event::ButtonReleased(Button::Right),
        }));
    }

    /// Moves to `at` and presses the left button there once.
    pub fn click(
        &mut self,
        at: Point,
    ) {
        self.move_to(at);
        self.button(true);
        self.button(false);
    }

    /// Moves to `at` and presses the left button there twice in a row.
    pub fn double_click(
        &mut self,
        at: Point,
    ) {
        self.click(at);
        self.button(true);
        self.button(false);
    }

    /// Turns the wheel by `lines` where the cursor is.
    pub fn wheel(
        &mut self,
        lines: f32,
    ) {
        self.scroll(0.0, lines);
    }

    /// Turns the wheel by `x` lines across and `y` lines along where the cursor is.
    pub fn scroll(
        &mut self,
        x: f32,
        y: f32,
    ) {
        let delta = ScrollDelta::Lines { x, y };
        self.event(Event::Mouse(mouse::Event::WheelScrolled { delta }));
    }

    /// Holds the modifier keys `held` from now.
    pub fn hold(
        &mut self,
        held: Modifiers,
    ) {
        self.modifiers = held;
        self.event(Event::Keyboard(keyboard::Event::ModifiersChanged(held)));
    }

    /// Presses `key` and lets it go, with the text it types if it types any.
    pub fn key(
        &mut self,
        key: Key,
        text: Option<SmolStr>,
    ) {
        let physical_key =
            keyboard::key::Physical::Unidentified(keyboard::key::NativeCode::Unidentified);
        let location = keyboard::Location::Standard;
        let modifiers = self.modifiers;
        self.event(Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key.clone(),
            physical_key,
            location,
            modifiers,
            repeat: false,
            text,
        }));
        self.event(Event::Keyboard(keyboard::Event::KeyReleased {
            key: key.clone(),
            modified_key: key,
            physical_key,
            location,
            modifiers,
        }));
    }

    /// Types `text`, a key for each character.
    pub fn typewrite(
        &mut self,
        text: &str,
    ) {
        for typed in text.chars() {
            let typed = SmolStr::new_inline(&typed.to_string());
            self.key(Key::Character(typed.clone()), Some(typed));
        }
    }

    /// Loads the file at `path` in place of the one open, as Load does once a file is picked.
    pub fn load(
        &mut self,
        path: &Path,
    ) {
        self.tell(Message::Loaded(Some(path.to_path_buf())));
        self.settle();
    }

    /// Names the file `path`, as the dialog of Save does for a file with no place, or names
    /// none, as that dialog does when it is closed.
    pub fn named(
        &mut self,
        path: Option<&Path>,
    ) {
        self.tell(Message::Named(path.map(Path::to_path_buf)));
        self.settle();
    }

    /// Does `command` as its button does.
    pub fn command(
        &mut self,
        command: Command,
    ) {
        self.tell(Message::Command(command));
        self.settle();
    }

    /// Ends Delay's wait, if the editor waits; returns whether it did.
    pub fn waited(&mut self) -> bool {
        let waits = self.editor.waits();
        if let Some((_, revision)) = waits {
            self.tell(Message::Waited(revision));
            self.settle();
        }
        waits.is_some()
    }

    /// Ends the time a gallery that plays shows its row for, if one plays; returns whether
    /// one did.
    pub fn stepped(&mut self) -> bool {
        let steps = self.editor.steps();
        let is_playing = steps.is_some();
        if let Some((frame, row)) = steps {
            self.tell(Message::Stepped(frame, row));
            self.settle();
        }
        is_playing
    }

    /// Makes the window as large as `size`.
    pub fn resize(
        &mut self,
        size: Size,
    ) {
        self.size = size;
        self.event(Event::Window(window::Event::Resized(size)));
    }

    /// Takes the focus of the system from the window, as another window does.
    pub fn unfocus(&mut self) {
        self.event(Event::Window(window::Event::Unfocused));
    }

    /// Waits `ms`, and has the window settle on what it shows then.
    pub fn rest(
        &mut self,
        ms: u32,
    ) {
        thread::sleep(Duration::from_millis(u64::from(ms)));
        self.settle();
    }

    /// Waits as long as a second press must come after a first to be no double press.
    pub fn pause(&mut self) {
        self.rest(450);
    }
}
