//! What a board keeps between views: its view, the state and order of its cards, a gesture.

use std::cell::Cell;
use std::collections::HashMap;
use std::hash::Hash;

use iced::advanced::layout::Layout;
use iced::advanced::mouse;
use iced::advanced::widget::Tree;
use iced::keyboard::Modifiers;
use iced::time::Instant;
use iced::widget::canvas::Cache;
use iced::{Color, Point, Rectangle, Size, Vector};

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
    pub stack: Option<Stack<Key>>,
    /// The last press of the left button, by which the next is told to be a second in a row.
    pub click: Option<mouse::Click>,
    /// The card of several selected that was pressed last, and where: let go there, it is
    /// selected alone.
    pub picked: Option<(Key, Point)>,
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

/// The card that a dragged one lies on and stacks with: armed at a time, which a frame gives.
pub(super) struct Stack<Key> {
    pub on: Key,
    pub until: Option<Instant>,
    pub is_armed: bool,
}

/// What a press that no card took has begun.
pub(super) enum Gesture<Key> {
    /// The view is dragged: where the cursor last was, and whether it has moved since the press.
    Pan { last: Point, is_moved: bool },
    /// A box is dragged between these two points among the cards, to select what it touches.
    Select { from: Point, to: Point },
    /// A card was pressed here, and is dragged this far among the cards once it is past a click,
    /// the other selected cards with it if it is one of them.
    Drag {
        key: Key,
        pressed: Point,
        by: Option<Vector>,
        is_selected: bool,
    },
    /// The grip of a card was pressed here, and dragged since to make the card this size.
    Resize {
        key: Key,
        pressed: Point,
        size: Size,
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
            stack: None,
            click: None,
            picked: None,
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

    /// Returns whether the dragged card has lain long enough on the card of `key` to stack with it.
    pub fn joins(
        &self,
        key: &Key,
    ) -> bool {
        self.stack
            .as_ref()
            .is_some_and(|stack| stack.is_armed && stack.on == *key)
    }

    /// Returns the card of `key` among `cards`, the ones the board is given.
    pub fn find<'a>(
        &self,
        cards: &'a [Card<Key>],
        key: &Key,
    ) -> Option<&'a Card<Key>> {
        cards.get(
            self.slots
                .get(key)?
                .at,
        )
    }

    /// Returns where `card` lies now: a drag takes it along, and a dragged grip gives its size.
    pub fn place(
        &self,
        card: &Card<Key>,
    ) -> Rectangle {
        match &self.gesture {
            Some(Gesture::Drag {
                key,
                by: Some(by),
                is_selected,
                ..
            }) if *key == card.key || *is_selected && card.is_selected => card.bounds + *by,
            Some(Gesture::Resize { key, size, .. }) if *key == card.key => Rectangle::new(
                card.bounds
                    .position(),
                *size,
            ),
            _ => card.bounds,
        }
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
        rotate(&mut self.shown, index);
    }
}

/// Returns the rectangle of which two points are opposite corners.
pub(super) fn between(
    from: Point,
    to: Point,
) -> Rectangle {
    let corner = Point::new(from.x.min(to.x), from.y.min(to.y));
    Rectangle::new(
        corner,
        Size::new((to.x - from.x).abs(), (to.y - from.y).abs()),
    )
}

/// Moves what is at `index` of `list` to its end, keeping the order of the rest.
pub(super) fn rotate<T>(
    list: &mut [T],
    index: usize,
) {
    if let Some(above) = list.get_mut(index..) {
        above.rotate_left(1);
    }
}
