//! What the window listens for beside its widgets: the end of Delay's wait, and the keys.

use std::thread;
use std::time::Duration;

use iced::futures::channel::mpsc::{self, UnboundedReceiver};
use iced::keyboard::Key;
use iced::keyboard::key::Named;
use iced::{Subscription, event, keyboard, mouse, window};

use super::figure::stepped;
use super::{Event, Window};
use crate::carry::Message::{Back, Copies};
use crate::{Command, Message};

/// Returns the wait of Delay, begun again for each file waited for, the pace of a gallery
/// that plays, begun again for each row it shows, and the keys pressed.
pub(super) fn waiting(window: &Window) -> Subscription<Event> {
    let wait = match window
        .editor
        .waits()
    {
        Some(wait) => Subscription::run_with(wait, waited).map(Event::Editor),
        None => Subscription::none(),
    };
    let step = match window
        .editor
        .steps()
    {
        Some(step) => Subscription::run_with(step, stepped).map(Event::Editor),
        None => Subscription::none(),
    };
    Subscription::batch([
        wait,
        step,
        event::listen_with(pressed),
    ])
}

/// Returns the command whose shortcut was pressed, unless a widget took the key for itself,
/// what a carry hears of beside the cursor: Alt, Escape, and the window left, and the press
/// that ends a step of undo, whichever widget took it.
fn pressed(
    event: iced::Event,
    status: event::Status,
    _: window::Id,
) -> Option<Event> {
    let carry = |message| Some(Event::Editor(Message::Carry(message)));
    match event {
        iced::Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
            carry(Copies(modifiers.alt()))
        }
        iced::Event::Window(window::Event::Unfocused)
        | iced::Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Escape),
            ..
        }) => carry(Back),
        iced::Event::Mouse(mouse::Event::ButtonPressed(_))
        | iced::Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Enter),
            ..
        }) => Some(Event::Editor(Message::Pressed)),
        iced::Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
            let command = Command::of(&key, modifiers);
            let command = command.filter(|_| status == event::Status::Ignored)?;
            Some(Event::Editor(Message::Command(command)))
        }
        _ => None,
    }
}

/// Returns what says, once the wait is over, which file was waited for.
fn waited(&(wait, revision): &(Duration, u64)) -> UnboundedReceiver<Message> {
    let (send, waited) = mpsc::unbounded();
    thread::spawn(move || {
        thread::sleep(wait);
        // a wait that another has replaced has no one to tell
        send.unbounded_send(Message::Waited(revision))
            .ok();
    });
    waited
}
