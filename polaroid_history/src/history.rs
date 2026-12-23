//! Where a window stands in the history of a pipeline file, and what it changes there.

use std::path::{Path, PathBuf};

use polaroid_core::Document;

use crate::file::{change, document, read, text};
use crate::store::{BRANCHES, Checkpoint, Id, LABELS, Place, Store};

/// Where a window stands in the history of a pipeline file; the history itself stays in its file.
#[derive(Clone, Debug)]
pub struct History {
    /// The pipeline file.
    file: PathBuf,
    place: Place,
}

impl History {
    /// Opens the history of the pipeline `file` where it was left, an empty one if it has none.
    pub fn open(file: &Path) -> Result<History, String> {
        Ok(History {
            place: read(file)?.place,
            file: file.to_owned(),
        })
    }

    /// Makes a change of the history and of the place of this window, or of neither.
    fn change(
        &mut self,
        make: impl FnOnce(&mut Store, &mut Place) -> Result<(), String>,
    ) -> Result<(), String> {
        self.place = change(&self.file, |store| {
            // another window may have deleted the checkpoint here, or this change does
            let mut place = self.place.clone();
            place.here = store.nearest(place.here);
            make(store, &mut place)?;
            place.here = store.nearest(place.here);
            Ok(place)
        })?;
        Ok(())
    }

    /// Returns the checkpoint that this window stands on, as the history was when it was read last.
    pub fn here(&self) -> Option<Id> {
        self.place.here
    }

    /// Returns which of the branches in `list` that end here the next checkpoint moves, if any.
    pub fn branch<'a>(
        &self,
        list: &'a [Checkpoint],
    ) -> Option<&'a String> {
        self.place
            .moves(list)
    }

    /// Returns every checkpoint, the newest first, and moves this window off one that was deleted.
    pub fn checkpoints(&mut self) -> Result<Vec<Checkpoint>, String> {
        let store = read(&self.file)?;
        self.place.here = store.nearest(self.place.here);
        Ok(store.list)
    }

    /// Returns the pipeline as it was at the checkpoint `id`.
    pub fn document(
        &self,
        id: Id,
    ) -> Result<Document, String> {
        let mut store = read(&self.file)?;
        let checkpoint = store
            .find(id)?
            .clone();
        let mut archive = store
            .before
            .ok_or("the history is empty")?;
        document(&mut archive, &checkpoint)
    }

    /// Sets a checkpoint of `document` on the one where this window stands, and stands on it then.
    pub fn set(
        &mut self,
        document: &Document,
        message: &str,
        time: &str,
    ) -> Result<(), String> {
        let text = text(document)?;
        let crc32 = crc32fast::hash(&text);
        self.change(|store, place| {
            let branch = place
                .moves(&store.list)
                .cloned();
            if let Some(branch) = &branch {
                store.unname(BRANCHES, branch)?;
            }
            let first = store
                .list
                .is_empty()
                .then(|| "main".to_owned());
            let id = store
                .free()
                .ok_or("no number is left")?;
            let checkpoint = Checkpoint {
                id,
                parent: place.here,
                message: message.to_owned(),
                time: time.to_owned(),
                branches: Vec::from_iter(branch.or(first)),
                labels: Vec::new(),
                crc32,
            };
            store
                .list
                .insert(0, checkpoint);
            store.added = Some((id, text));
            store.settle(|_| true);
            *place = Place {
                here: Some(id),
                branch: store
                    .find(id)?
                    .branches
                    .last()
                    .cloned(),
            };
            Ok(())
        })
    }

    /// Goes to the checkpoint `id`, and returns the pipeline as it was there; nothing is written.
    pub fn go(
        &mut self,
        id: Id,
    ) -> Result<Document, String> {
        let (document, list) = (self.document(id)?, self.checkpoints()?);
        self.place.here = Some(id);
        // it is meant from now on, whichever other branches come to end here
        self.place.branch = self
            .place
            .moves(&list)
            .cloned();
        Ok(document)
    }

    /// Lets the next window that opens the pipeline file stand where this one does.
    pub fn rest(&mut self) -> Result<(), String> {
        let store = read(&self.file)?;
        // an archive that is away for a moment gets no empty one in its place
        if store.place == self.place
            || store
                .list
                .is_empty()
        {
            return Ok(());
        }
        self.change(|store, place| {
            store.place = place.clone();
            Ok(())
        })
    }

    /// Begins the branch `name` at the checkpoint `at`; the next one set there moves it.
    pub fn begin_branch(
        &mut self,
        name: &str,
        at: Id,
    ) -> Result<(), String> {
        self.change(|store, place| {
            let name = store.name(BRANCHES, name, at)?;
            // the next window may stand there too
            for place in [place, &mut store.place] {
                if place.here == Some(at) {
                    place.branch = Some(name.clone());
                }
            }
            Ok(())
        })
    }

    /// Gives the branch `old` the name `name`.
    pub fn rename_branch(
        &mut self,
        old: &str,
        name: &str,
    ) -> Result<(), String> {
        self.change(|store, place| {
            let end = store.unname(BRANCHES, old)?;
            let name = store.name(BRANCHES, name, end)?;
            if place
                .branch
                .as_deref()
                == Some(old)
            {
                place.branch = Some(name);
            }
            Ok(())
        })
    }

    /// Deletes the branch `name` that ends `at`, with what only it leads to, but not the one here.
    pub fn delete_branch(
        &mut self,
        name: &str,
        at: Id,
    ) -> Result<(), String> {
        self.change(|store, place| {
            if store.unname(BRANCHES, name)? != at {
                return Err(format!("another window moved the branch `{name}` on"));
            }
            if place.here == Some(at)
                && store
                    .find(at)?
                    .branches
                    .is_empty()
            {
                return Err(format!(
                    "the window stands at the end of `{name}`: go to another checkpoint first"
                ));
            }
            store.settle(|id| Some(id) == place.here);
            Ok(())
        })
    }

    /// Puts the label `name` on the checkpoint `at`.
    pub fn add_label(
        &mut self,
        name: &str,
        at: Id,
    ) -> Result<(), String> {
        self.change(|store, _| {
            store
                .name(LABELS, name, at)
                .map(drop)
        })
    }

    /// Takes the label `name` away; what only it led to stays, and begins a branch then.
    pub fn remove_label(
        &mut self,
        name: &str,
    ) -> Result<(), String> {
        self.change(|store, _| {
            store.unname(LABELS, name)?;
            store.settle(|_| true);
            Ok(())
        })
    }

    /// Deletes the checkpoint `id`: what stood on it stands on its parent, and no other one goes.
    pub fn delete(
        &mut self,
        id: Id,
    ) -> Result<(), String> {
        self.change(|store, _| {
            let gone = store
                .find(id)?
                .clone();
            store
                .list
                .retain(|checkpoint| checkpoint.id != id);
            store
                .gone
                .insert(id, gone.parent);
            for checkpoint in &mut store.list {
                if checkpoint.parent == Some(id) {
                    checkpoint.parent = gone.parent;
                }
            }
            if let Some(parent) = gone.parent {
                store
                    .find(parent)?
                    .branches
                    .extend(gone.branches);
            }
            store.settle(|_| true);
            Ok(())
        })
    }
}
