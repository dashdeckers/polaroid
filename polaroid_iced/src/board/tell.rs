//! What a board tells the window: each a message it makes of a gesture, if it was asked to.

use iced::advanced::Shell;
use iced::{Point, Size, Vector};

use super::{Board, Card, View, Wire};

impl<'a, Key, Message> Board<'a, Key, Message> {
    /// Tells at its release which card was dragged and how far, among the cards.
    pub fn on_move(
        mut self,
        on_move: impl Fn(Key, Vector) -> Message + 'a,
    ) -> Self {
        self.on_move = Some(Box::new(on_move));
        self
    }

    /// Tells the card that was pressed twice in a row on what it holds, which then drags nothing.
    pub fn on_double_press(
        mut self,
        on_double_press: impl Fn(Key) -> Message + 'a,
    ) -> Self {
        self.on_double_press = Some(Box::new(on_double_press));
        self
    }

    /// Tells where on the board the button was let go and which card lies there, or that it was
    /// let go off the board, outside the window too. What the cards hold is told of it before.
    pub fn on_release(
        mut self,
        on_release: impl Fn(Option<(Point, Option<Key>)>) -> Message + 'a,
    ) -> Self {
        self.on_release = Some(Box::new(on_release));
        self
    }

    /// Tells the view that a turn of the wheel makes, that of a pan at its release, and the one
    /// it shows all its cards from where it is given none.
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

    /// Tells the keys of the cards that are selected now, whenever a gesture changes which are.
    pub fn on_select(
        mut self,
        on_select: impl Fn(Vec<Key>) -> Message + 'a,
    ) -> Self {
        self.on_select = Some(Box::new(on_select));
        self
    }

    /// Asks whether a card dragged onto another stacks with it: the message, if it gives one, is
    /// told in place of the move when the card is let go there after it lay there a while.
    pub fn on_stack(
        mut self,
        on_stack: impl Fn(Key, Key) -> Option<Message> + 'a,
    ) -> Self {
        self.on_stack = Some(Box::new(on_stack));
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

    /// Tells a right press on the background or on a selected card, to have a menu opened:
    /// where among the cards it is.
    pub fn on_menu(
        mut self,
        on_menu: impl Fn(Point) -> Message + 'a,
    ) -> Self {
        self.on_menu = Some(Box::new(on_menu));
        self
    }
}

impl<Key: Clone + PartialEq, Message> Board<'_, Key, Message> {
    /// Tells the cards that `picks` holds for, unless they are the ones selected now.
    pub(super) fn select(
        &self,
        shell: &mut Shell<'_, Message>,
        picks: impl Fn(&Card<Key>) -> bool,
    ) {
        let keys = |picks: &dyn Fn(&Card<Key>) -> bool| -> Vec<Key> {
            self.cards
                .iter()
                .filter(|card| picks(card))
                .map(|card| card.key.clone())
                .collect()
        };
        let (picked, was) = (keys(&picks), keys(&|card| card.is_selected));
        if let (true, Some(on_select)) = (picked != was, &self.on_select) {
            shell.publish(on_select(picked));
        }
    }
}
