//! How a board is drawn: its cards in view under its pan and zoom, and the cursor over them.

use std::hash::Hash;

use iced::advanced::layout::Layout;
use iced::advanced::widget::Tree;
use iced::advanced::{Renderer as _, Widget, mouse, renderer};
use iced::{Rectangle, Renderer, Theme};

use super::Board;
use super::state::{Gesture, State};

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
        let over = self
            .over(state, local)
            .filter(|_| {
                state
                    .gesture
                    .is_none()
                    && cursor.is_over(bounds)
            });
        renderer.with_layer(clip, |renderer| {
            renderer.with_transformation(onto, |renderer| {
                for (index, (built, tree)) in self
                    .built
                    .iter()
                    .zip(&tree.children)
                    .enumerate()
                {
                    let layout = state.laid(&built.card, tree);
                    let cursor = match over == Some(index) {
                        true => local,
                        false => local.obstruct(),
                    };
                    // the text of a layer is over all its shapes, so each card is one
                    renderer.with_layer(seen, |renderer| {
                        built
                            .content
                            .draw(tree, renderer, theme, style, layout, cursor, &seen);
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
        let over = self
            .over(state, local)
            .filter(|_| cursor.is_over(bounds))
            .and_then(|index| {
                self.built
                    .get(index)
                    .zip(
                        tree.children
                            .get(index),
                    )
            });
        match (&state.gesture, over) {
            (Some(Gesture::Pan(_) | Gesture::Drag { by: Some(_), .. }), _) => {
                mouse::Interaction::Grabbing
            }
            (_, Some((built, tree))) => built
                .content
                .mouse_interaction(tree, state.laid(&built.card, tree), local, &seen, renderer),
            (_, None) => mouse::Interaction::None,
        }
    }
}
