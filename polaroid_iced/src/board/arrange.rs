//! The layout of a board: which cards are in view, built and laid out, each with its state.

use std::hash::Hash;

use iced::advanced::Widget;
use iced::advanced::layout::Limits;
use iced::advanced::widget::Tree;
use iced::{Fill, Renderer, Size};

use super::state::{Slot, State};
use super::{Board, Built};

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
        for slot in state
            .slots
            .values_mut()
        {
            slot.is_given = false;
        }
        for card in &self.cards {
            // a card that is new lies over all that were there
            let slot = state
                .slots
                .entry(card.key.clone())
                .or_insert_with(|| {
                    state.top += 1;
                    Slot {
                        z: state.top,
                        tree: None,
                        is_given: true,
                    }
                });
            slot.is_given = true;
        }
        state
            .slots
            .retain(|_, slot| slot.is_given);

        let seen = state
            .view
            .seen(tree.size);
        self.built = self
            .cards
            .iter()
            .filter_map(|card| {
                let is_seen = state
                    .place(&card.key, card.bounds)
                    .intersects(&seen);
                let slot = state
                    .slots
                    .get_mut(&card.key)
                    .filter(|_| is_seen)?;
                let mut content = (self.content)(&card.key);
                let tree = slot
                    .tree
                    .get_or_insert_with(|| Tree::new(&content));
                tree.diff(&mut content);
                let size = card.bounds.size();
                content.layout(tree, renderer, &Limits::new(size, size));
                Some(Built {
                    key: card.key.clone(),
                    bounds: card.bounds,
                    z: slot.z,
                    content,
                })
            })
            .collect();
        self.built
            .sort_by_key(|built| built.z);
    }

    /// Returns whether a card came into view or left it since the cards in view were built.
    pub(super) fn is_stale(
        &self,
        state: &State<Key>,
        size: Size,
    ) -> bool {
        let seen = state
            .view
            .seen(size);
        let is_seen = |key: &Key, bounds| {
            state
                .place(key, bounds)
                .intersects(&seen)
        };
        let shown = self
            .cards
            .iter()
            .filter(|card| is_seen(&card.key, card.bounds))
            .count();
        shown != self.built.len()
            || !self
                .built
                .iter()
                .all(|built| is_seen(&built.key, built.bounds))
    }
}
