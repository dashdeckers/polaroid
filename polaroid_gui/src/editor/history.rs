//! The history as the editor uses it: a checkpoint of the file set, and the file as it was at one.

use std::mem;

use polaroid_history::Id;

use super::Editor;
use crate::history::Message;

impl Editor {
    /// Takes in what the program's clock reads, which a checkpoint that is set now says.
    pub fn dated(
        &mut self,
        time: String,
    ) {
        self.history.time = time;
    }

    /// Reads the history of the file again, as another window may have changed it.
    pub(super) fn look(&mut self) {
        let path = self
            .file
            .path
            .as_deref();
        self.history
            .look(path);
    }

    /// Takes in what happened in the panel of the history, which says why something could not be.
    pub(super) fn history(
        &mut self,
        message: Message,
    ) {
        let done = match message {
            Message::Set => self.set(),
            Message::Go(id) => self.visit(id),
            Message::Do => self.history.act(),
            message => {
                return self
                    .history
                    .update(message);
            }
        };
        // another window may be why
        if done.is_err() {
            self.look();
        }
        self.history.refused = done.err();
    }

    /// Sets a checkpoint of the file and saves it, if it changed since the one here.
    fn set(&mut self) -> Result<(), String> {
        // a second press may come before the window is drawn again
        if self
            .history
            .is_changed(&self.document)
        {
            self.history
                .set(&self.document, "no message")?;
            self.save();
        }
        Ok(())
    }

    /// Puts the file as it was at the checkpoint `id` in place of this one, as a step of undo.
    fn visit(
        &mut self,
        id: Id,
    ) -> Result<(), String> {
        let (document, stood) = self
            .history
            .go(id, &self.document)?;
        let before = mem::replace(&mut self.document, document);
        self.undo
            .step(before, &self.keys, None, stood);
        self.keys
            .renew(&self.document);
        self.turned();
        Ok(())
    }
}
