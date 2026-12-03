//! How a board is drawn: its cards in view under its pan and zoom, and the cursor over them.

use std::hash::Hash;

use iced::advanced::layout::Layout;
use iced::advanced::widget::Tree;
use iced::advanced::{Renderer as _, Widget, mouse, renderer};
use iced::{Rectangle, Renderer, Theme};

use super::state::{Gesture, State};
use super::{Board, Built};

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
                for (index, built) in self
                    .built
                    .iter()
                    .enumerate()
                {
                    let Some((tree, layout)) = self.laid(state, built) else {
                        continue;
                    };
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
            })
            .and_then(|built| {
                self.laid(state, built)
                    .zip(Some(built))
            });
        match (&state.gesture, over) {
            (Some(Gesture::Pan(_) | Gesture::Drag { by: Some(_), .. }), _) => {
                mouse::Interaction::Grabbing
            }
            (_, Some(((tree, layout), built))) => built
                .content
                .mouse_interaction(tree, layout, local, &seen, renderer),
            (_, None) => mouse::Interaction::None,
        }
    }

    /// Returns the state of a card in view and where it is laid out among the cards.
    fn laid<'a>(
        &self,
        state: &'a State<Key>,
        built: &Built<'_, Key, Message>,
    ) -> Option<(&'a Tree, Layout)> {
        let tree = state.tree(&built.key)?;
        let place = state.place(&built.key, built.bounds);
        Some((tree, Layout::new(tree.size).move_to(place.position())))
    }
}
