//! What a board keeps between views: the state and order of its cards, a gesture.

use std::cell::Cell;
use std::collections::HashMap;
use std::hash::Hash;

use iced::advanced::mouse;
use iced::advanced::widget::Tree;
use iced::keyboard::Modifiers;
use iced::time::Instant;
use iced::widget::canvas::Cache;
use iced::{Color, Point, Rectangle, Size, Transformation, Vector};

use super::{Card, View};

/// What a board keeps between views: the state and order of its cards, a gesture.
pub(super) struct State<Key> {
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
    /// Where each wire starts and ends among the cards, the drawing of those, and the colour
    /// and the view it is of.
    pub ends: Vec<(Point, Point)>,
    pub wires: Cache,
    pub drawn: Cell<(Color, View)>,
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
    /// The view was taken hold of here, and is dragged this far once the cursor moved.
    Pan { pressed: Point, by: Option<Vector> },
    /// A box is dragged between these two points among the cards, to select what it touches.
    Select { from: Point, to: Point },
    /// A card was pressed at this point among the cards, and is dragged this far once it is past a
    /// click, the other selected cards with it if it is one of them.
    Drag {
        key: Key,
        pressed: Point,
        by: Option<Vector>,
        is_selected: bool,
    },
    /// The grip of a card was pressed at this point among the cards, and dragged since to make the
    /// card this size.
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
            slots: HashMap::new(),
            shown: Vec::new(),
            top: 0,
            gesture: None,
            stack: None,
            click: None,
            picked: None,
            ends: Vec::new(),
            wires: Cache::new(),
            drawn: Cell::new((Color::TRANSPARENT, View::default())),
            modifiers: Modifiers::empty(),
        }
    }
}

impl<Key: Eq + Hash> State<Key> {
    /// Returns where a board that is given `view` is panned to now: a drag takes the view along.
    pub fn view(
        &self,
        view: View,
    ) -> View {
        match self.gesture {
            Some(Gesture::Pan { by: Some(by), .. }) => view.panned(by),
            _ => view,
        }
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

    /// Returns how what `card` holds comes to the screen, where `onto` takes what lies among the
    /// cards: it is laid out at the origin, as iced takes no place of a widget to be negative.
    pub fn within(
        &self,
        card: &Card<Key>,
        onto: Transformation,
    ) -> Transformation {
        let place = self.place(card);
        onto * Transformation::translate(place.x, place.y)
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
