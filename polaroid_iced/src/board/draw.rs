//! How a board is drawn: its wires, over them its cards in view, and the cursor over those.

use std::hash::Hash;

use iced::advanced::layout::Layout;
use iced::advanced::widget::Tree;
use iced::advanced::{Renderer as _, Widget, mouse, renderer};
use iced::{Rectangle, Renderer, Theme};

use super::Board;
use super::adorn::{adorn, halo, sweep};
use super::card::Spot;
use super::state::{Gesture, State, between};
use crate::theme::Scheme;

impl<Key, Message> Board<'_, Key, Message>
where
    Key: Clone + Eq + Hash + 'static,
{
    /// Draws the cards in view from the lowest to the top, each a layer of its own.
    #[expect(
        clippy::too_many_arguments,
        reason = "all that `Widget::draw` is given"
    )]
    pub(super) fn paint(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };
        let state = tree
            .state
            .downcast_ref::<State<Key>>();
        let onto = state
            .view(self.given(bounds.size()))
            .onto(bounds.position());
        let (local, seen) = (cursor * onto.inverse(), clip * onto.inverse());
        let hit = self
            .hit(state, local, bounds.size())
            .filter(|_| {
                state
                    .gesture
                    .is_none()
                    && cursor.is_over(bounds)
            });
        let scheme = Scheme::of(theme);
        renderer.with_layer(clip, |renderer| {
            self.strung(state, renderer, theme, bounds);
            renderer.with_transformation(onto, |renderer| {
                for (index, (built, tree)) in self
                    .built
                    .iter()
                    .zip(&tree.children)
                    .enumerate()
                {
                    let layout = state.laid(&built.card, tree);
                    let cursor = match hit == Some((index, Spot::Held)) {
                        true => local,
                        false => local.obstruct(),
                    };
                    // the text of a layer is over all its shapes, so each card is one
                    renderer.with_layer(seen, |renderer| {
                        let card = &built.card;
                        if card.is_selected || state.joins(&card.key) {
                            halo(renderer, scheme, layout.bounds(), onto);
                        }
                        built
                            .content
                            .draw(tree, renderer, theme, style, layout, cursor, &seen);
                        adorn(renderer, scheme, &built.card, layout.bounds(), onto);
                    });
                }
            });
            if let Some(Gesture::Select { from, to }) = &state.gesture {
                // over the cards, so in a layer of its own
                let swept = between(*from, *to) * onto;
                renderer.with_layer(clip, |renderer| sweep(renderer, scheme, swept));
            }
        });
    }

    /// Returns the cursor of a gesture, or else of what the top card under the cursor holds.
    pub(super) fn interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let bounds = layout.bounds();
        let state = tree
            .state
            .downcast_ref::<State<Key>>();
        let onto = state
            .view(self.given(bounds.size()))
            .onto(bounds.position());
        let (local, seen) = (cursor * onto.inverse(), *viewport * onto.inverse());
        let hit = self
            .hit(state, local, bounds.size())
            .filter(|_| cursor.is_over(bounds));
        let over = hit.and_then(|(index, _)| {
            self.built
                .get(index)
                .zip(
                    tree.children
                        .get(index),
                )
        });
        match (&state.gesture, hit, over) {
            (Some(Gesture::Pan { .. } | Gesture::Drag { by: Some(_), .. }), ..) => {
                mouse::Interaction::Grabbing
            }
            (Some(Gesture::Wire { .. }), ..) | (None, Some((_, Spot::Port(_))), _) => {
                mouse::Interaction::Crosshair
            }
            (Some(Gesture::Resize { .. }), ..) | (None, Some((_, Spot::Grip)), _) => {
                mouse::Interaction::ResizingDiagonallyDown
            }
            (_, _, Some((built, tree))) => {
                let within = built
                    .content
                    .mouse_interaction(tree, state.laid(&built.card, tree), local, &seen, renderer);
                // a card is dragged by all of it that takes no press of its own
                match (within, &self.on_move) {
                    (mouse::Interaction::None, Some(_)) => mouse::Interaction::Grab,
                    _ => within,
                }
            }
            _ => mouse::Interaction::None,
        }
    }
}
