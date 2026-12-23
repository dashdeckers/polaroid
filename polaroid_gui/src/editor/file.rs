//! New, Reset, Load and Save: the file is replaced whole, and written where it is. And an
//! edit of it.

use std::mem;
use std::path::PathBuf;
use std::sync::Arc;

use polaroid_core::Document;
use polaroid_edit::{Edit, apply};
use polaroid_work::Ask;
use serde_json::json;

use super::Editor;
use crate::Told;
use crate::shown::firsts;

impl Editor {
    /// Returns the title of the window: the name of the file, and a mark while it is unsaved.
    pub fn title(&self) -> String {
        self.file
            .title(&self.document)
    }

    /// Returns what a worker that is started is asked first: to open the file.
    pub fn opens(&self) -> Ask {
        self.file.open()
    }

    /// Checks whether the file has a place on disk; one that has none is named by its first Save.
    pub fn is_named(&self) -> bool {
        self.file
            .path
            .is_some()
    }

    /// Returns the output directory the file names, beside itself; one with no place has none.
    pub fn output(&self) -> Option<PathBuf> {
        let beside = self
            .file
            .path
            .as_ref()?
            .parent()?;
        Some(
            beside.join(
                &self
                    .document
                    .directory,
            ),
        )
    }

    /// Checks whether the file has changes that are not written.
    pub(super) fn is_unsaved(&self) -> bool {
        self.file
            .is_unsaved(&self.document)
    }

    /// Opens `document` of the file at `path` in place of what is open, and returns what it asks.
    pub(super) fn replace(
        &mut self,
        document: Document,
        path: Option<PathBuf>,
    ) -> Vec<Ask> {
        let (mut next, asks) = Editor::open(Arc::new(document), path, self.file.allow());
        next.history
            .is_shown = self
            .history
            .is_shown;
        // all that is of the old file goes with it, and what is the window's own stays
        *self = Editor {
            mode: self.mode,
            delay: self.delay,
            scheme: self.scheme,
            help: self.help,
            sidebar: self.sidebar.clone(),
            clipboard: mem::take(&mut self.clipboard),
            ..next
        };
        asks
    }

    /// Opens the file anew in new workers, as a process that runs loads and unloads no plugin
    /// and looks for none again; the plugin `unloaded` is no longer allowed for this window
    /// alone either.
    pub(super) fn reopen(
        &mut self,
        unloaded: Option<&str>,
    ) -> Vec<Ask> {
        if let Some(plugin) = unloaded {
            self.file
                .disallow(plugin);
        }
        self.told = Told::default();
        (self.is_checking, self.is_collecting) = (false, false);
        vec![self.opens()]
    }

    /// Loads the file at `path` in place of what is open; one that does not read is only said.
    pub(super) fn load(
        &mut self,
        path: PathBuf,
    ) -> Vec<Ask> {
        match Document::load(&path) {
            Ok(document) => self.replace(document, Some(path)),
            Err(fault) => {
                self.said = Some(fault.to_string());
                Vec::new()
            }
        }
    }

    /// Loads the file anew from where it lies, in place of what stands and is not saved.
    pub(super) fn reset(&mut self) -> Vec<Ask> {
        let path = self
            .file
            .path
            .clone();
        path.map_or_else(Vec::new, |path| self.load(path))
    }

    /// Writes the file, and where the window stands into its history; why one could not be is said.
    pub(super) fn save(&mut self) {
        self.said = self
            .file
            .save(&self.document)
            .or_else(|| self.history.rest());
    }

    /// Gives the file its place on disk, writes it there, and returns what new workers are asked.
    pub(super) fn name(
        &mut self,
        path: PathBuf,
    ) -> Ask {
        self.file.path = Some(path);
        // its history is the one beside it, though another place was picked just before
        self.history.stand = None;
        self.save();
        self.look();
        // what a file reads and writes is found from where it lies, so nothing told before holds
        self.told = Told::default();
        self.is_checking = false;
        self.is_collecting = false;
        self.opens()
    }

    /// Makes `edit`; one that is refused is said and changes nothing.
    pub(super) fn make(
        &mut self,
        edit: &Edit,
    ) {
        let around = self.told.around();
        // an edit that would move a card its node gives no place keeps where each such card lies
        let made = apply(&self.document, &around, edit).and_then(|applied| {
            match self.pins(&applied.document) {
                pins if pins.is_empty() => Ok(applied),
                pins => {
                    let pinned = pins
                        .into_iter()
                        .chain([edit.clone()]);
                    apply(&self.document, &around, &Edit::All(pinned.collect()))
                }
            }
        });
        match made {
            Err(why) => self.said = Some(why),
            Ok(applied) => {
                self.said = None;
                let before = mem::replace(&mut self.document, Arc::new(applied.document));
                self.undo
                    .step(before, &self.keys, edit.place(), None);
                self.keys
                    .follow(&applied.came);
                self.revision += u64::from(!edit.is_ui_alone());
            }
        }
    }

    /// Returns the puts that write where each card shown lies whose node gives no place, if the
    /// file `after` lays any of them elsewhere; else none.
    fn pins(
        &self,
        after: &Document,
    ) -> Vec<Edit> {
        let known = self
            .told
            .known
            .as_ref();
        let unplaced = |document| {
            self.chosen
                .canvas
                .nodes(document, known)
                .map(|(_, nodes)| firsts(nodes))
                .unwrap_or_default()
        };
        let (were, are) = (unplaced(&self.document), unplaced(after));
        let moves = are
            .iter()
            .any(|(id, at)| {
                were.get(id)
                    .is_some_and(|was| was != at)
            });
        if !moves {
            return Vec::new();
        }
        let cards = self
            .shown
            .cards
            .values()
            .filter(|card| were.contains_key(&card.id));
        cards
            .flat_map(|card| {
                let at = card
                    .bounds
                    .position();
                [
                    ("/ui/x", at.x),
                    ("/ui/y", at.y),
                ]
                .map(|(to, at)| card.put(to, Some(json!(at.round() as i64))))
            })
            .collect()
    }
}
