//! What a board keeps between views: its view, the state and order of its cards, a gesture.

use std::collections::HashMap;
use std::hash::Hash;

use iced::advanced::widget::Tree;
use iced::keyboard::Modifiers;
use iced::time::Instant;
use iced::{Point, Rectangle, Vector};

use super::View;

/// What a board keeps between views: its view, the state and order of its cards, a gesture.
pub(super) struct State<Key> {
    pub view: View,
    /// Each card that is given, by its key.
    pub slots: HashMap<Key, Slot>,
    /// The place in the order of the card on top, which the next one raised goes over.
    pub top: u64,
    pub gesture: Option<Gesture<Key>>,
    /// The view changed and is not told yet: when it is settled, once a redraw gave the time.
    pub unsettled: Option<Option<Instant>>,
    pub modifiers: Modifiers,
}

/// What a board keeps of a card: its place in the order, and its state once it was in view.
pub(super) struct Slot {
    pub z: u64,
    pub tree: Option<Tree>,
    pub is_given: bool,
}

/// What a press that no card took has begun.
pub(super) enum Gesture<Key> {
    /// The view is dragged: where the cursor last was.
    Pan(Point),
    /// A card was pressed here, and is dragged this far among the cards once it is past a click.
    Drag {
        key: Key,
        pressed: Point,
        by: Option<Vector>,
    },
}

impl<Key> Default for State<Key> {
    fn default() -> Self {
        Self {
            view: View::default(),
            slots: HashMap::new(),
            top: 0,
            gesture: None,
            unsettled: None,
            modifiers: Modifiers::empty(),
        }
    }
}

impl<Key: Eq + Hash> State<Key> {
    /// Returns how far the card of `key` is dragged from where it was given, if it is.
    pub fn dragged(
        &self,
        key: &Key,
    ) -> Option<Vector> {
        match &self.gesture {
            Some(Gesture::Drag { key: held, by, .. }) if held == key => *by,
            _ => None,
        }
    }

    /// Returns where a card given at `bounds` lies now: a drag takes it along.
    pub fn place(
        &self,
        key: &Key,
        bounds: Rectangle,
    ) -> Rectangle {
        bounds
            + self
                .dragged(key)
                .unwrap_or_default()
    }

    /// Brings the card of `key` over all others, and returns its new place in the order.
    pub fn raise(
        &mut self,
        key: &Key,
    ) -> u64 {
        self.top += 1;
        if let Some(slot) = self
            .slots
            .get_mut(key)
        {
            slot.z = self.top;
        }
        self.top
    }

    /// Returns the state of the card of `key`, if it was ever in view.
    pub fn tree(
        &self,
        key: &Key,
    ) -> Option<&Tree> {
        self.slots
            .get(key)?
            .tree
            .as_ref()
    }

    /// Returns the state of the card of `key` to change, if it was ever in view.
    pub fn tree_mut(
        &mut self,
        key: &Key,
    ) -> Option<&mut Tree> {
        self.slots
            .get_mut(key)?
            .tree
            .as_mut()
    }
}
