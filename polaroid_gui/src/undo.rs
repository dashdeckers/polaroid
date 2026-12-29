//! Undo and redo: the files to go back and forward to.

use std::mem;
use std::sync::Arc;

use polaroid_core::Document;
use polaroid_edit::Place;

use crate::Keys;

/// The files to go back and forward to, each with the keys its nodes had and its number: pointers,
/// not copies.
#[derive(Default)]
pub struct Undo {
    back: Vec<(Arc<Document>, Keys, u64)>,
    forward: Vec<(Arc<Document>, Keys, u64)>,
    /// The one place the newest edit of the step put at, so that a drag or typing is one step.
    last: Option<Place>,
}

impl Undo {
    /// How many steps back are kept, the newest ones.
    pub const MOST: usize = 200;

    /// Keeps the file as it was before an edit at `place`, with its keys and its number, unless the
    /// edit before put there too.
    pub fn step(
        &mut self,
        document: Arc<Document>,
        keys: &Keys,
        revision: u64,
        place: Option<&Place>,
    ) {
        self.forward.clear();
        if place.is_none() || place != self.last.as_ref() {
            self.back
                .push((document, keys.clone(), revision));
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

    /// Swaps `document`, `keys` and `revision` with a step back, or one forward: says whether there
    /// was one.
    pub fn go(
        &mut self,
        is_back: bool,
        document: &mut Arc<Document>,
        keys: &mut Keys,
        revision: &mut u64,
    ) -> bool {
        self.end();
        let (from, to) = match is_back {
            true => (&mut self.back, &mut self.forward),
            false => (&mut self.forward, &mut self.back),
        };
        let Some((before, had, was)) = from.pop() else {
            return false;
        };
        to.push((
            mem::replace(document, before),
            mem::replace(keys, had),
            mem::replace(revision, was),
        ));
        true
    }
}
