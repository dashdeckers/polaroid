//! Stacks as the editor keeps them one: what goes to every card of a stack, and its badge.

use iced::Vector;
use polaroid_edit::{Edit, Root};
use serde_json::json;

use super::Editor;
use crate::theme::tile::SPREAD;
use crate::{Key, card};

/// What a card shares with the cards it is stacked with, beside its args: its place, its size,
/// and whether it is open.
const SHARED: [&str; 5] = [
    "/ui/x", "/ui/y", "/ui/w", "/ui/h", "/ui/open",
];

impl Editor {
    /// Makes `edit` as a person made it of a card: what it puts into the args of a card that is
    /// stacked, or into what the stack shares else, goes to every card of the stack alike.
    pub(super) fn edit(
        &mut self,
        edit: &Edit,
    ) {
        let edit = self.stacked(edit);
        // what is typed in a pick is taken with the edit it makes
        self.chain
            .update(card::chain::Message::Typed(None));
        self.make(&edit);
    }

    /// Returns `edit` with each put that a stack shares made for every card of the stack.
    fn stacked(
        &self,
        edit: &Edit,
    ) -> Edit {
        let shown = &self.shown;
        match edit {
            Edit::All(edits) => {
                let edits = edits
                    .iter()
                    .map(|edit| self.stacked(edit));
                Edit::All(edits.collect())
            }
            Edit::Put(place, value) => {
                let at = place.at.as_str();
                let key = match &place.root {
                    Root::Node(spot) if spot.list == shown.list => self
                        .keys
                        .of(&spot.list)
                        .get(spot.at),
                    _ => None,
                };
                let stack = key
                    .filter(|_| at.starts_with("/args") || SHARED.contains(&at))
                    .and_then(|key| {
                        shown
                            .stacks
                            .get(&shown.base(*key))
                    });
                let Some(stack) = stack else {
                    return edit.clone();
                };
                let cards = stack
                    .iter()
                    .filter_map(|key| shown.cards.get(key));
                Edit::All(
                    cards
                        .map(|card| card.put(at, value.clone()))
                        .collect(),
                )
            }
            edit => edit.clone(),
        }
    }

    /// Lays the card `key`, and the cards stacked with it, on the card `on`: each takes its
    /// place, its size and whether it is open, and `key` is the one on top.
    pub(super) fn stack(
        &mut self,
        key: Key,
        on: Key,
    ) {
        let known = self
            .told
            .known
            .as_ref();
        let nodes = self
            .chosen
            .canvas
            .nodes(&self.document, known);
        let cards = &self.shown.cards;
        let ui = cards
            .get(&on)
            .zip(nodes)
            .and_then(|(on, (_, nodes))| {
                Some(
                    &nodes
                        .get(on.spot.at)?
                        .ui,
                )
            });
        let (Some(card), Some(ui)) = (cards.get(&key), ui) else {
            return;
        };
        let lies = |at: &str| {
            ui.pointer(at.strip_prefix("/ui")?)
                .cloned()
        };
        let edit = Edit::All(
            SHARED
                .map(|at| card.put(at, lies(at)))
                .into(),
        );
        self.edit(&edit);
        self.raise(key);
    }

    /// Brings the card `key` to the top of its stack.
    fn raise(
        &mut self,
        key: Key,
    ) {
        let raised = &mut self.chosen.raised;
        raised.retain(|raised| *raised != key);
        raised.push(key);
    }

    /// Brings the card under `key`, which is on top of its stack, to the top.
    pub(super) fn next(
        &mut self,
        key: Key,
    ) {
        let shown = &self.shown;
        let stack = shown
            .stacks
            .get(&shown.base(key));
        let next = stack.and_then(|stack| stack.get(1));
        if let Some(next) = next.copied() {
            self.raise(next);
        }
    }

    /// Lays the cards of the stack of `key` apart: each a step right of and below the one
    /// before, and the one on top where the stack was.
    pub(super) fn spread(
        &mut self,
        key: Key,
    ) {
        let shown = &self.shown;
        let stack = shown
            .stacks
            .get(&shown.base(key));
        let cards = stack
            .into_iter()
            .flatten()
            .filter_map(|key| shown.cards.get(key));
        let puts = cards
            .enumerate()
            .flat_map(|(nth, card)| {
                let step = nth as f32 * SPREAD;
                let at = card
                    .bounds
                    .position()
                    + Vector::new(step, step);
                [
                    ("/ui/x", at.x),
                    ("/ui/y", at.y),
                ]
                .map(|(to, at)| card.put(to, Some(json!(at.round() as i64))))
            });
        // each card has a place of its own here, so this is no edit of the stack as one
        let edit = Edit::All(puts.collect());
        self.make(&edit);
    }
}
