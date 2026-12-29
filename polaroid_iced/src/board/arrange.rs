//! The layout of a board: which cards are in view, built and laid out, each with its state.

use std::hash::Hash;

use iced::advanced::Widget;
use iced::advanced::layout::Limits;
use iced::advanced::widget::Tree;
use iced::{Fill, Renderer, Size};

use super::state::{Gesture, Slot, State};
use super::{Board, Built, Card, View};

impl<Key, Message> Board<'_, Key, Message>
where
    Key: Clone + Eq + Hash + 'static,
{
    /// Builds and lays out the cards in view, each with the state it had, and forgets those gone.
    pub(super) fn arrange(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &Limits,
    ) {
        tree.size = limits.resolve(Fill, Fill, Size::ZERO);
        let state = tree
            .state
            .downcast_mut::<State<Key>>();
        // the state of each card that was in view goes back to its key
        for (key, child) in state
            .shown
            .drain(..)
            .zip(
                tree.children
                    .drain(..),
            )
        {
            if let Some(slot) = state
                .slots
                .get_mut(&key)
            {
                slot.tree = Some(child);
            }
        }
        for (at, card) in self
            .cards
            .iter()
            .enumerate()
        {
            // a card that is new lies over all that were there
            let slot = state
                .slots
                .entry(card.key.clone())
                .or_insert_with(|| {
                    state.top += 1;
                    Slot {
                        at,
                        z: state.top,
                        tree: None,
                    }
                });
            slot.at = at;
        }
        state
            .slots
            .retain(|key, slot| {
                self.cards
                    .get(slot.at)
                    .is_some_and(|card| card.key == *key)
            });
        self.string(state);

        let seen = state
            .view(self.given(tree.size))
            .seen(tree.size);
        let mut built: Vec<_> = self
            .cards
            .iter()
            .filter_map(|card| {
                let place = state.place(card);
                let slot = state
                    .slots
                    .get_mut(&card.key)
                    .filter(|_| place.intersects(&seen))?;
                let mut content = (self.content)(&card.key);
                let mut child = slot
                    .tree
                    .take()
                    .unwrap_or_else(|| Tree::new(&content));
                child.diff(&mut content);
                content.layout(
                    &mut child,
                    renderer,
                    &Limits::new(place.size(), place.size()),
                );
                let card = card.clone();
                Some((slot.z, Built { card, content }, child))
            })
            .collect();
        built.sort_by_key(|(z, ..)| *z);
        state.shown = built
            .iter()
            .map(|(_, built, _)| {
                built
                    .card
                    .key
                    .clone()
            })
            .collect();
        (self.built, tree.children) = built
            .into_iter()
            .map(|(_, built, child)| (built, child))
            .unzip();
    }

    /// Returns the view it is given; a board of `size` that is given none shows all its cards.
    pub(super) fn given(
        &self,
        size: Size,
    ) -> View {
        self.view
            .unwrap_or_else(|| {
                self.cards
                    .iter()
                    .map(|card| card.bounds)
                    .reduce(|all, bounds| all.union(&bounds))
                    .map_or_else(View::default, |all| View::showing(all, size))
            })
    }

    /// Lays out again, at the size it has now, the card whose grip is dragged.
    pub(super) fn resize(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
    ) {
        let state = tree
            .state
            .downcast_ref::<State<Key>>();
        let Some(Gesture::Resize { key, size, .. }) = &state.gesture else {
            return;
        };
        let resized = self
            .built
            .iter_mut()
            .zip(&mut tree.children)
            .find(|(built, _)| built.card.key == *key);
        if let Some((built, child)) = resized {
            built
                .content
                .layout(child, renderer, &Limits::new(*size, *size));
        }
    }

    /// Returns whether a card came into view or left it since the cards in view were built.
    pub(super) fn is_stale(
        &self,
        state: &State<Key>,
        size: Size,
    ) -> bool {
        let seen = state
            .view(self.given(size))
            .seen(size);
        let is_seen = |card: &Card<Key>| {
            state
                .place(card)
                .intersects(&seen)
        };
        let shown = self
            .cards
            .iter()
            .filter(|card| is_seen(card))
            .count();
        shown != self.built.len()
            || !self
                .built
                .iter()
                .all(|built| is_seen(&built.card))
    }
}
