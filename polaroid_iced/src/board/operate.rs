//! The operations of a board: it passes each to its cards in view.

use std::hash::Hash;

use iced::advanced::Widget;
use iced::advanced::layout::Layout;
use iced::advanced::widget::{Operation, Tree};
use iced::{Rectangle, Renderer};

use super::Board;
use super::placed::Placed;
use super::state::State;

impl<Key, Message> Board<'_, Key, Message>
where
    Key: Clone + Eq + Hash + 'static,
{
    /// Passes `operation` to the cards in view.
    pub(super) fn pass(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        let state = tree
            .state
            .downcast_ref::<State<Key>>();
        operation.container(self.id.as_ref(), bounds, viewport);
        // the cards are laid out among themselves, and an operation asks where on the screen
        let onto = state
            .view(self.given(bounds.size()))
            .onto(bounds.position());
        let seen = *viewport * onto.inverse();
        operation.traverse(&mut |operation| {
            let mut placed = Placed { operation, onto };
            for (built, tree) in self
                .built
                .iter_mut()
                .zip(&mut tree.children)
            {
                let layout = state.laid(&built.card, tree);
                built
                    .content
                    .operate(tree, layout, &seen, renderer, &mut placed);
            }
        });
    }
}
