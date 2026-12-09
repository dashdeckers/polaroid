//! The sheets of the notes, each set on a thread of its own.

use std::thread;

use iced::Task;
use iced::futures::channel::oneshot;

use super::{Event, Window};
use crate::{Message, Picture, sheet};

/// Sets `markup` on a thread of its own, which Typst may take long for: returns it with its
/// picture, or with why there is none.
async fn set(markup: String) -> (String, Result<Picture, String>) {
    let (send, set) = oneshot::channel();
    let typst = markup.clone();
    thread::spawn(move || {
        send.send(sheet::set(&typst))
            .ok()
    });
    let lost = |_| Err("the thread that set the note ended".to_owned());
    (
        markup,
        set.await
            .unwrap_or_else(lost),
    )
}

impl Window {
    /// Has each sheet that the editor shows and does not hold set, and the editor told of it.
    pub(super) fn sheets(&mut self) -> Task<Event> {
        let sets = self
            .editor
            .sets()
            .into_iter()
            .map(|markup| Task::perform(set(markup), |(markup, set)| Message::Sheet(markup, set)));
        Task::batch(sets).map(Event::Editor)
    }
}
