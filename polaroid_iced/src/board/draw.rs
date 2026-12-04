//! How a board is drawn: its wires, over them its cards in view, and the cursor over those.

use std::hash::Hash;

use iced::advanced::layout::Layout;
use iced::advanced::widget::Tree;
use iced::advanced::{Renderer as _, Widget, mouse, renderer};
use iced::{Point, Rectangle, Renderer, Size, Theme, border};

use super::Board;
use super::state::{Gesture, State};
use crate::theme::Scheme;
use crate::theme::board::PORT;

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
            .view
            .onto(bounds.position());
        let (local, seen) = (cursor * onto.inverse(), clip * onto.inverse());
        let hit = self
            .hit(state, local)
            .filter(|_| {
                state
                    .gesture
                    .is_none()
                    && cursor.is_over(bounds)
            });
        let port = |at: Point| renderer::Quad {
            bounds: Rectangle::new(at, Size::ZERO).expand(PORT),
            border: border::rounded(PORT),
            ..renderer::Quad::default()
        };
        let ink = Scheme::of(theme).outline;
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
                    let cursor = match hit == Some((index, None)) {
                        true => local,
                        false => local.obstruct(),
                    };
                    // the text of a layer is over all its shapes, so each card is one
                    renderer.with_layer(seen, |renderer| {
                        built
                            .content
                            .draw(tree, renderer, theme, style, layout, cursor, &seen);
                        for (_, at) in built
                            .card
                            .ports(layout.bounds())
                        {
                            renderer.fill_quad(port(at), ink);
                        }
                    });
                }
            });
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
            .view
            .onto(bounds.position());
        let (local, seen) = (cursor * onto.inverse(), *viewport * onto.inverse());
        let hit = self
            .hit(state, local)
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
            (Some(Gesture::Pan(_) | Gesture::Drag { by: Some(_), .. }), ..) => {
                mouse::Interaction::Grabbing
            }
            (Some(Gesture::Wire { .. }), ..) | (None, Some((_, Some(_))), _) => {
                mouse::Interaction::Crosshair
            }
            (_, _, Some((built, tree))) => built
                .content
                .mouse_interaction(tree, state.laid(&built.card, tree), local, &seen, renderer),
            _ => mouse::Interaction::None,
        }
    }
}
