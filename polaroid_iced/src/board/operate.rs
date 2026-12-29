//! The operations of a board: it passes each to its cards in view, and one asks it for a view.

use std::any::Any;
use std::hash::Hash;

use iced::advanced::Widget;
use iced::advanced::layout::Layout;
use iced::advanced::widget::operation::Outcome;
use iced::advanced::widget::{Id, Operation, Tree};
use iced::{Rectangle, Renderer};

use super::placed::Placed;
use super::state::State;
use super::{Board, View};

/// Returns the operation that asks the board of `id` for the view that shows all its cards.
pub fn fit(id: impl Into<Id>) -> impl Operation<View> {
    Fit {
        id: id.into(),
        view: None,
    }
}

/// The operation that asks the board of an id for a view, and the view once it is told.
struct Fit {
    id: Id,
    view: Option<View>,
}

impl Operation<View> for Fit {
    fn traverse(
        &mut self,
        operate: &mut dyn FnMut(&mut dyn Operation<View>),
    ) {
        operate(self);
    }

    fn custom(
        &mut self,
        id: Option<&Id>,
        _bounds: Rectangle,
        state: &mut dyn Any,
    ) {
        if id == Some(&self.id) {
            self.view = state
                .downcast_ref::<View>()
                .copied();
        }
    }

    fn finish(&self) -> Outcome<View> {
        self.view
            .map_or(Outcome::None, Outcome::Some)
    }
}

impl<Key, Message> Board<'_, Key, Message>
where
    Key: Clone + Eq + Hash + 'static,
{
    /// Holds out to `operation` the view that shows all the cards, then passes it to those in view.
    pub(super) fn pass(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        let mut whole = self
            .cards
            .iter()
            .map(|card| card.bounds)
            .reduce(|all, bounds| all.union(&bounds))
            .map_or_else(View::default, |all| View::showing(all, bounds.size()));
        operation.custom(self.id.as_ref(), bounds, &mut whole);
        let state = tree
            .state
            .downcast_ref::<State<Key>>();
        operation.container(self.id.as_ref(), bounds, viewport);
        // the cards are laid out among themselves, and an operation asks where on the screen
        let onto = state
            .view(self.view)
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
