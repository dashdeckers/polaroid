//! The operations of a board: it passes each to its cards in view, and one has it show them all.

use std::any::Any;
use std::hash::Hash;

use iced::advanced::Widget;
use iced::advanced::layout::{Layout, Limits};
use iced::advanced::widget::{Id, Operation, Tree};
use iced::{Rectangle, Renderer};

use super::placed::Placed;
use super::state::State;
use super::{Board, View};

/// Returns the operation that has the board of `id` show all its cards.
pub fn fit<T>(id: impl Into<Id>) -> impl Operation<T> {
    Fit(id.into())
}

/// The operation that asks the board of an id to show all its cards.
struct Fit(Id);

/// What a board holds out to an operation: whether it is asked to show all its cards.
struct Asked(bool);

impl<T> Operation<T> for Fit {
    fn traverse(
        &mut self,
        operate: &mut dyn FnMut(&mut dyn Operation<T>),
    ) {
        operate(self);
    }

    fn custom(
        &mut self,
        id: Option<&Id>,
        _bounds: Rectangle,
        state: &mut dyn Any,
    ) {
        if let (true, Some(asked)) = (id == Some(&self.0), state.downcast_mut::<Asked>()) {
            asked.0 = true;
        }
    }
}

impl<Key, Message> Board<'_, Key, Message>
where
    Key: Clone + Eq + Hash + 'static,
{
    /// Shows all the cards if `operation` asks for it, then passes it to the cards in view.
    pub(super) fn pass(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        let mut asked = Asked(false);
        operation.custom(self.id.as_ref(), bounds, &mut asked);
        let all = self
            .cards
            .iter()
            .map(|card| card.bounds)
            .reduce(|all, bounds| all.union(&bounds));
        if let (true, Some(all)) = (asked.0, all) {
            let state = tree
                .state
                .downcast_mut::<State<Key>>();
            state.view = View::showing(all, bounds.size());
            state.stir();
            self.arrange(tree, renderer, &Limits::new(bounds.size(), bounds.size()));
        }
        let state = tree
            .state
            .downcast_ref::<State<Key>>();
        operation.container(self.id.as_ref(), bounds, viewport);
        // the cards are laid out among themselves, and an operation asks where on the screen
        let onto = state
            .view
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
