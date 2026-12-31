//! The sheets of the notes, each set on a thread of its own.

use std::thread;

use iced::futures::channel::oneshot;

use crate::{Picture, sheet};

/// Sets `markup` on a thread of its own, which Typst may take long for: returns it with its
/// picture, or with why there is none.
pub(super) async fn set(markup: String) -> (String, Result<Picture, String>) {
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
