//! What a board keeps between views: its view, the state and order of its cards, a gesture.

use std::cell::Cell;
use std::collections::HashMap;
use std::hash::Hash;

use iced::advanced::layout::Layout;
use iced::advanced::widget::Tree;
use iced::keyboard::Modifiers;
use iced::time::Instant;
use iced::widget::canvas::Cache;
use iced::{Color, Point, Rectangle, Vector};

use super::{Card, View};

/// What a board keeps between views: its view, the state and order of its cards, a gesture.
pub(super) struct State<Key> {
    pub view: View,
    /// Each card that is given, by its key.
    pub slots: HashMap<Key, Slot>,
    /// The keys of the cards in view, in the order of the widget tree's children: their states.
    pub shown: Vec<Key>,
    /// The place in the order of the card on top, which the next one raised goes over.
    pub top: u64,
    pub gesture: Option<Gesture<Key>>,
    /// Where each wire starts and ends among the cards, the drawing of those, and its colour.
    pub ends: Vec<(Point, Point)>,
    pub wires: Cache,
    pub ink: Cell<Color>,
    /// The view changed and is not told yet: when it is settled, once a redraw gave the time.
    pub unsettled: Option<Option<Instant>>,
    pub modifiers: Modifiers,
}

/// What a board keeps of a card: where it is among those given, its place in the order, and its
/// state while it is out of view.
pub(super) struct Slot {
    pub at: usize,
    pub z: u64,
    pub tree: Option<Tree>,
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
    /// A wire is dragged from this card and output to this point among the cards.
    Wire { from: (Key, usize), to: Point },
}

impl<Key> Default for State<Key> {
    fn default() -> Self {
        Self {
            view: View::default(),
            slots: HashMap::new(),
            shown: Vec::new(),
            top: 0,
            gesture: None,
            ends: Vec::new(),
            wires: Cache::new(),
            ink: Cell::new(Color::TRANSPARENT),
            unsettled: None,
            modifiers: Modifiers::empty(),
        }
    }
}

impl<Key: Eq + Hash> State<Key> {
    /// Notes that the view changed: the wires are drawn anew, and the view told once it settled.
    pub fn stir(&mut self) {
        self.wires.clear();
        self.unsettled = Some(None);
    }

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

    /// Returns where `card` lies now: a drag takes it along from where it was given.
    pub fn place(
        &self,
        card: &Card<Key>,
    ) -> Rectangle {
        card.bounds
            + self
                .dragged(&card.key)
                .unwrap_or_default()
    }

    /// Returns where a card in view is laid out among the cards, its state being `tree`.
    pub fn laid(
        &self,
        card: &Card<Key>,
        tree: &Tree,
    ) -> Layout {
        Layout::new(tree.size).move_to(
            self.place(card)
                .position(),
        )
    }

    /// Brings the card at `index` of those in view over all others.
    pub fn raise(
        &mut self,
        index: usize,
    ) {
        self.top += 1;
        if let Some(slot) = self
            .shown
            .get(index)
            .and_then(|key| {
                self.slots
                    .get_mut(key)
            })
        {
            slot.z = self.top;
        }
        if let Some(above) = self
            .shown
            .get_mut(index..)
        {
            above.rotate_left(1);
        }
    }
}
