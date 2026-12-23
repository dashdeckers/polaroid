//! Undo and redo: the files to go back and forward to.

use std::mem;
use std::sync::Arc;

use polaroid_core::Document;
use polaroid_edit::Place;

use crate::Keys;
use crate::history::Stand;

/// What a step brings back: a file, the keys its nodes had, and where the window stood if it moved.
type Step = (Arc<Document>, Keys, Option<Stand>);

/// The files to go back and forward to, each with the keys its nodes had: pointers, not copies.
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

    /// Keeps the file as it was, unless the edit before put at `place` too, and where it `stood`.
    pub fn step(
        &mut self,
        document: Arc<Document>,
        keys: &Keys,
        place: Option<&Place>,
        stood: Option<Stand>,
    ) {
        self.forward.clear();
        if place.is_none() || place != self.last.as_ref() {
            self.back
                .push((document, keys.clone(), stood));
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

    /// Swaps `document`, `keys` and `stand` with a step back or forward, and says if there was one.
    pub fn go(
        &mut self,
        is_back: bool,
        document: &mut Arc<Document>,
        keys: &mut Keys,
        stand: &mut Option<Stand>,
    ) -> bool {
        self.end();
        let (from, to) = match is_back {
            true => (&mut self.back, &mut self.forward),
            false => (&mut self.forward, &mut self.back),
        };
        let Some((before, had, stood)) = from.pop() else {
            return false;
        };
        let stood = stood.and_then(|stood| stand.replace(stood));
        to.push((
            mem::replace(document, before),
            mem::replace(keys, had),
            stood,
        ));
        true
    }
}
