//! What a board tells the window: each a message it makes of a gesture, if it was asked to.

use iced::{Size, Vector};

use super::{Board, View, Wire};

impl<'a, Key, Message> Board<'a, Key, Message> {
    /// Tells at its release which card was dragged and how far, among the cards.
    pub fn on_move(
        mut self,
        on_move: impl Fn(Key, Vector) -> Message + 'a,
    ) -> Self {
        self.on_move = Some(Box::new(on_move));
        self
    }

    /// Tells the view once a pan or a zoom has settled.
    pub fn on_view(
        mut self,
        on_view: impl Fn(View) -> Message + 'a,
    ) -> Self {
        self.on_view = Some(Box::new(on_view));
        self
    }

    /// Tells at its release which card's grip was dragged and what size that makes the card.
    pub fn on_resize(
        mut self,
        on_resize: impl Fn(Key, Size) -> Message + 'a,
    ) -> Self {
        self.on_resize = Some(Box::new(on_resize));
        self
    }

    /// Tells the wire that was dragged from an output and let go on an input of another card.
    pub fn on_wire(
        mut self,
        on_wire: impl Fn(Wire<Key>) -> Message + 'a,
    ) -> Self {
        self.on_wire = Some(Box::new(on_wire));
        self
    }

    /// Tells the card and which of its inputs took a right press, to have it unwired.
    pub fn on_unwire(
        mut self,
        on_unwire: impl Fn(Key, usize) -> Message + 'a,
    ) -> Self {
        self.on_unwire = Some(Box::new(on_unwire));
        self
    }
}
