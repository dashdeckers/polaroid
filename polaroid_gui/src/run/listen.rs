//! What the window listens for beside its widgets: the end of Delay's wait, and the keys.

use std::thread;
use std::time::Duration;

use iced::futures::channel::mpsc::{self, UnboundedReceiver};
use iced::{Subscription, event, keyboard, window};

use super::{Event, Window};
use crate::{Command, Message};

/// Returns the wait of Delay, begun again for each file waited for, and the keys pressed.
pub(super) fn waiting(window: &Window) -> Subscription<Event> {
    let wait = match window
        .editor
        .waits()
    {
        Some(wait) => Subscription::run_with(wait, waited).map(Event::Editor),
        None => Subscription::none(),
    };
    Subscription::batch([
        wait,
        event::listen_with(pressed),
    ])
}

/// Returns the command whose shortcut was pressed, unless a widget took the key for itself.
fn pressed(
    event: iced::Event,
    status: event::Status,
    _: window::Id,
) -> Option<Event> {
    let iced::Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return None;
    };
    let command = Command::of(&key, modifiers).filter(|_| status == event::Status::Ignored)?;
    Some(Event::Editor(Message::Command(command)))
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
