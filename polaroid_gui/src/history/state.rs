//! What the panel keeps of the history of the file, and what happens in it.

use std::path::Path;
use std::sync::Arc;

use polaroid_core::Document;
use polaroid_history::{Checkpoint, History, Id};
use serde_json::Value;

/// What the panel says of a file that has no place on disk.
const UNNAMED: &str = "Save the pipeline first: its history lies beside its file.";

/// What a checkpoint says that was set because the window went to another one.
const KEPT: &str = "kept before going elsewhere";

/// What the panel keeps of the history of the file.
#[derive(Default)]
pub struct State {
    pub is_shown: bool,
    /// Where the window stands; nowhere where the file has no history that reads.
    pub stand: Option<Stand>,
    /// The checkpoints as they were read last, the newest first.
    pub list: Vec<Checkpoint>,
    /// Why they could not be read, if so.
    pub why: Option<String>,
    /// What is typed as what changed since the checkpoint here.
    pub message: String,
    /// Why what was asked last could not be done.
    pub refused: Option<String>,
    chosen: Option<Id>,
    pub(super) asked: Option<Act>,
    /// What the program's clock read last, which a checkpoint set now says.
    pub time: String,
}

/// Where the window stands in the history of its file, and the pipeline as it was there.
#[derive(Clone)]
pub struct Stand {
    history: History,
    document: Option<Arc<Document>>,
}

/// What is done with the chosen checkpoint, or with a name on it, once it is named or confirmed.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    /// A branch of this name begins at it.
    Begin(String),
    /// A label of this name is put on it.
    Label(String),
    /// The branch of the first name is called the second.
    Rename(String, String),
    /// The branch of this name is deleted, with what only it leads to.
    DeleteBranch(String),
    DeleteLabel(String),
    Delete,
}

/// What happens in the panel of the history.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// This is typed as what changed.
    Typed(String),
    /// A checkpoint is to be set.
    Set,
    /// This checkpoint was pressed, which chooses it, or none where it was chosen.
    Choose(Id),
    /// The window is to go to this checkpoint.
    Go(Id),
    /// This is to be done with the chosen checkpoint, once it is named or confirmed; or nothing is.
    Ask(Option<Act>),
    /// This is typed as the name that was asked for.
    Name(String),
    /// What was asked for is named or confirmed.
    Do,
}

impl State {
    /// Reads the history of the file at `path` again, or opens it where none was read yet.
    pub fn look(
        &mut self,
        path: Option<&Path>,
    ) {
        if self.stand.is_none() {
            let history = path
                .ok_or_else(|| UNNAMED.to_owned())
                .and_then(History::open);
            match history {
                Ok(history) => {
                    self.stand = Some(Stand {
                        history,
                        document: None,
                    });
                }
                Err(why) => self.why = Some(why),
            }
        }
        self.read();
    }

    /// Reads the checkpoints again, and the pipeline of the one here.
    fn read(&mut self) {
        let Some(stand) = &mut self.stand else {
            return;
        };
        let history = &mut stand.history;
        (self.list, self.why) = match history.checkpoints() {
            Ok(list) => (list, None),
            Err(why) => (Vec::new(), Some(why)),
        };
        stand.document = history
            .here()
            .and_then(|here| {
                history
                    .document(here)
                    .ok()
            })
            .map(Arc::new);
    }

    /// Returns the checkpoint that is chosen, if it is there still.
    pub(super) fn chosen(&self) -> Option<&Checkpoint> {
        self.find(self.chosen)
    }

    /// Returns the checkpoint that the window stands on, if it is there still.
    pub fn here(&self) -> Option<&Checkpoint> {
        self.find(
            self.stand
                .as_ref()?
                .history
                .here(),
        )
    }

    /// Returns the checkpoint `id` as it was read last.
    fn find(
        &self,
        id: Option<Id>,
    ) -> Option<&Checkpoint> {
        self.list
            .iter()
            .find(|checkpoint| Some(checkpoint.id) == id)
    }

    /// Returns the branch that the next checkpoint goes on; with none it begins one.
    pub(super) fn branch(&self) -> Option<&String> {
        self.stand
            .as_ref()?
            .history
            .branch(&self.list)
    }

    /// Returns the pipeline as it was at the checkpoint that the window stands on.
    fn there(&self) -> Option<&Document> {
        self.stand
            .as_ref()?
            .document
            .as_deref()
    }

    /// Checks whether `document` differs from that of the checkpoint that the window stands on.
    pub fn is_changed(
        &self,
        document: &Document,
    ) -> bool {
        self.there()
            .map(text)
            != Some(text(document))
    }

    /// Takes in what is typed, chosen or asked; the rest is done to the file too, by the editor.
    pub fn update(
        &mut self,
        message: Message,
    ) {
        self.refused = None;
        match message {
            Message::Typed(typed) => self.message = typed,
            Message::Choose(id) => {
                self.asked = None;
                self.chosen = (self.chosen != Some(id)).then_some(id);
            }
            Message::Ask(act) => self.asked = act,
            Message::Name(typed) => {
                if let Some(Act::Begin(name) | Act::Label(name) | Act::Rename(_, name)) =
                    &mut self.asked
                {
                    *name = typed;
                }
            }
            Message::Set | Message::Go(_) | Message::Do => {}
        }
    }

    /// Sets a checkpoint of `document`, which says what is typed, or `unsaid` where nothing is.
    pub fn set(
        &mut self,
        document: &Document,
        unsaid: &str,
    ) -> Result<(), String> {
        let stand = self
            .stand
            .as_mut()
            .ok_or(UNNAMED)?;
        let message = match self.message.trim() {
            "" => unsaid,
            typed => typed,
        };
        stand
            .history
            .set(document, message, &self.time)?;
        self.message.clear();
        self.read();
        Ok(())
    }

    /// Goes to the checkpoint `id`: returns its pipeline, and where the window stood before.
    pub fn go(
        &mut self,
        id: Id,
        document: &Document,
    ) -> Result<(Arc<Document>, Option<Stand>), String> {
        // another window may have deleted the checkpoint here
        self.read();
        let next = self
            .stand
            .as_ref()
            .ok_or(UNNAMED)?
            .history
            .document(id)?;
        // what neither has is set as one first, but a card laid open to look at is no work
        let work = text(&closed(document));
        let is_kept = [self.there(), Some(&next)]
            .into_iter()
            .flatten()
            .any(|kept| text(&closed(kept)) == work);
        if !is_kept {
            self.set(document, KEPT)?;
        }
        let stood = self.stand.clone();
        if let Some(stand) = &mut self.stand {
            stand
                .history
                .go(id)?;
        }
        self.read();
        Ok((Arc::new(next), stood))
    }

    /// Does what was asked for with the chosen checkpoint; it stays asked if it cannot be.
    pub fn act(&mut self) -> Result<(), String> {
        let (Some(stand), Some(at), Some(act)) = (&mut self.stand, self.chosen, &self.asked) else {
            return Ok(());
        };
        let history = &mut stand.history;
        match act {
            Act::Begin(name) => history.begin_branch(name, at),
            Act::Label(name) => history.add_label(name, at),
            Act::Rename(old, name) => history.rename_branch(old, name),
            Act::DeleteBranch(name) => history.delete_branch(name, at),
            Act::DeleteLabel(name) => history.remove_label(name),
            Act::Delete => history.delete(at),
        }?;
        self.asked = None;
        self.read();
        Ok(())
    }

    /// Lets the next window that opens the file stand where this one does; returns why it cannot.
    pub fn rest(&mut self) -> Option<String> {
        self.stand
            .as_mut()?
            .history
            .rest()
            .err()
    }
}

/// Returns `document` as its file has it, which tells apart what differs in its order alone.
fn text(document: &Document) -> String {
    serde_json::to_string(document).unwrap_or_default()
}

/// Returns `document` with every card closed.
fn closed(document: &Document) -> Document {
    let mut document = document.clone();
    let groups = document
        .groups
        .values_mut()
        .flat_map(|group| &mut group.nodes);
    for node in document
        .nodes
        .iter_mut()
        .chain(groups)
    {
        let ui = node
            .ui
            .as_object_mut();
        if ui.is_some_and(|ui| {
            ui.shift_remove("open")
                .is_some()
                && ui.is_empty()
        }) {
            node.ui = Value::Null;
        }
    }
    document
}
