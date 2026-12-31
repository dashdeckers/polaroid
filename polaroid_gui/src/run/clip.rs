//! The clipboard as the program reads it: the clock at a copy, and its file as the window opens.

use jiff::Zoned;

use super::Window;
use crate::Message;
use crate::clipboard::{self, Clipboard};

/// Returns what the system's clock reads, as an entry of the clipboard says when it was copied.
#[expect(
    clippy::disallowed_methods,
    reason = "the program reads the clock: an entry of the clipboard says when it was copied"
)]
pub(super) fn clock() -> String {
    Zoned::now()
        .strftime("%Y-%m-%d %H:%M:%S")
        .to_string()
}

impl Window {
    /// Tells the editor what the file of the clipboard holds, as the window opens.
    pub(super) fn read(&mut self) {
        let Ok(user) = &self.user else {
            return;
        };
        let read = match Clipboard::read(user.directory()) {
            Ok(entries) => clipboard::Message::Read(entries),
            Err(why) => clipboard::Message::Unkept(why),
        };
        self.editor
            .update(Message::Clipboard(read));
    }
}
