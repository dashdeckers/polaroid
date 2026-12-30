//! What the window listens for beside its widgets: the end of Delay's wait, and the press that ends
//! a step of undo.

use std::thread;
use std::time::Duration;

use iced::futures::channel::mpsc::{self, UnboundedReceiver};
use iced::keyboard::Key;
use iced::keyboard::key::Named;
use iced::{Subscription, event, keyboard, mouse, window};

use super::figure::stepped;
use super::{Event, Window};
use crate::Message;

/// Returns the wait of Delay, begun again for each file waited for, the pace of a gallery
/// that plays, begun again for each row it shows, and the press that ends a step of undo.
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

/// Returns the press that ends a step of undo, whichever widget took it: of a button of the mouse,
/// or of a key after which something else is typed.
fn pressed(
    event: iced::Event,
    _: event::Status,
    _: window::Id,
) -> Option<Event> {
    let is_end = match event {
        iced::Event::Mouse(event) => matches!(event, mouse::Event::ButtonPressed(_)),
        iced::Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => match key {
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
    is_end.then_some(Event::Editor(Message::Pressed))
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
