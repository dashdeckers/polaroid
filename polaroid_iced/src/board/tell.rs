//! What a board tells the window.

use iced::advanced::Shell;
use iced::{Point, Size, Vector};

use super::{Board, Card, View, Wire};

/// What a board tells: what a gesture on it came to, for the window to make a message of.
#[derive(Clone, Debug, PartialEq)]
pub enum Told<Key> {
    /// This card was dragged this far among the cards, and let go.
    Moved(Key, Vector),
    /// The first card was let go on the second after it lay there a while. It is asked while the
    /// card is dragged too: only two that a message is made of stack, and others are moved.
    Stacked(Key, Key),
    /// The grip of this card was dragged and let go, which makes the card this size.
    Resized(Key, Size),
    /// This card was pressed twice in a row on what it holds, which then drags nothing.
    Pressed(Key),
    /// These are the cards that are selected now, as a gesture changed which are.
    Selected(Vec<Key>),
    /// This wire was dragged from an output and let go on an input of another card.
    Wired(Wire<Key>),
    /// This input of this card took a right press, to have it unwired.
    Unwired(Key, usize),
    /// The background or a selected card took a right press here among the cards, to have a menu
    /// opened.
    Menu(Point),
    /// This is the view from now: a turn of the wheel made it, a pan that was let go, or the board
    /// itself, which shows all its cards where it is given none.
    Viewed(View),
    /// The button was let go here on the board and on this card, or off the board, outside the
    /// window too. What the cards hold is told of it before.
    Released(Option<(Point, Option<Key>)>),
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
        if picked != was {
            self.tell(shell, Told::Selected(picked));
        }
    }

    /// Tells the window `told`, if it makes a message of it.
    pub(super) fn tell(
        &self,
        shell: &mut Shell<'_, Message>,
        told: Told<Key>,
    ) {
        if let Some(message) = (self.tells)(told) {
            shell.publish(message);
        }
    }
}
