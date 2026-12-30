//! Undo and redo: what stood before each edit, to go back to, and forward again.

use std::collections::BTreeSet;
use std::sync::Arc;

use polaroid_core::Document;
use polaroid_edit::Place;

use crate::{Canvas, File, Keys, Lies};

/// What stands at a time: the file with what the window knows it by, and where a person is in it.
/// The file is a pointer, not a copy.
pub struct Step {
    /// The file.
    pub document: Arc<Document>,
    /// The keys of its nodes.
    pub keys: Keys,
    /// Its number.
    pub revision: u64,
    /// The canvas shown.
    pub canvas: Canvas,
    /// What is selected on it.
    pub selected: BTreeSet<Lies>,
    /// The file on disk, where the step leads into another one.
    pub file: Option<File>,
}

/// The steps to go back and forward to.
#[derive(Default)]
pub struct Undo {
    back: Vec<Step>,
    forward: Vec<Step>,
    /// The one place the newest edit of the step put at, so that a drag or typing is one step.
    last: Option<Place>,
}

impl Undo {
    /// How many steps back are kept, the newest ones.
    pub const MOST: usize = 200;

    /// Keeps what stood before an edit at `place`, unless the edit before put there too.
    pub fn step(
        &mut self,
        stood: Step,
        place: Option<&Place>,
    ) {
        self.forward.clear();
        if place.is_none() || place != self.last.as_ref() {
            self.back
                .push(stood);
            let over = self
                .back
                .len()
                .saturating_sub(Undo::MOST);
            self.back
                .drain(..over);
        }
        self.last = place.cloned();
    }

    /// Ends the step: the edit after this one is a step of its own, wherever it puts.
    pub fn end(&mut self) {
        self.last = None;
    }

    /// Checks whether there is a step back, or one forward.
    pub fn has(
        &self,
        is_back: bool,
    ) -> bool {
        let steps = match is_back {
            true => &self.back,
            false => &self.forward,
        };
        !steps.is_empty()
    }

    /// Returns the newest step back, or the next one forward, if there is one, and keeps what
    /// `stands` for the way there again.
    pub fn go(
        &mut self,
        is_back: bool,
        stands: Step,
    ) -> Option<Step> {
        self.end();
        let (from, to) = match is_back {
            true => (&mut self.back, &mut self.forward),
            false => (&mut self.forward, &mut self.back),
        };
        let step = from.pop()?;
        // a step into another file is led back out of that one
        to.push(Step {
            file: step
                .file
                .as_ref()
                .and(stands.file),
            ..stands
        });
        Some(step)
    }
}
