//! What a board makes of an event: its cards see it first, then what none took is a gesture.

use std::hash::Hash;

use iced::advanced::layout::Layout;
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, Widget, mouse};
use iced::{Event, Rectangle, Renderer, keyboard};

use super::Board;
use super::card::Hit;
use super::scaled::seen;
use super::state::State;
use crate::theme::board::PORT;

impl<Key, Message> Board<'_, Key, Message>
where
    Key: Clone + Eq + Hash + 'static,
{
    /// Gives `event` to the cards in view, then makes of it what no card took.
    #[expect(
        clippy::too_many_arguments,
        reason = "all that `Widget::update` is given"
    )]
    pub(super) fn handle(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree
            .state
            .downcast_mut::<State<Key>>();
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(held)) => state.modifiers = *held,
            // a gesture still under way at a press lost its release
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => state.gesture = None,
            _ => {}
        }
        let is_wheel = matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. }));
        let is_free = state
            .gesture
            .is_none();
        let onto = state
            .view
            .onto(bounds.position());
        let local = cursor * onto.inverse();
        let hit = self
            .hit(state, local)
            .filter(|_| cursor.is_over(bounds));
        // with Ctrl the wheel pans whatever is under the cursor, and during a gesture it zooms
        if !is_wheel
            || is_free
                && !state
                    .modifiers
                    .command()
        {
            let (event, viewport) = (seen(event, onto.inverse()), *viewport * onto.inverse());
            for (index, (built, tree)) in self
                .built
                .iter_mut()
                .zip(&mut tree.children)
                .enumerate()
            {
                // the top card under the cursor alone sees it, off its ports and in no gesture
                let cursor = match is_free && hit == Some((index, None)) {
                    true => local,
                    false => local.obstruct(),
                };
                let layout = state.laid(&built.card, tree);
                built
                    .content
                    .update(tree, &event, layout, cursor, renderer, shell, &viewport);
            }
        }
        self.act(tree, event, bounds, cursor, hit, shell);
    }

    /// Returns which of the cards in view is the top one under the cursor, and on which port.
    pub(super) fn hit(
        &self,
        state: &State<Key>,
        local: mouse::Cursor,
    ) -> Option<Hit> {
        let at = local.position()?;
        self.built
            .iter()
            .enumerate()
            .rev()
            .find_map(|(index, built)| {
                let place = state.place(&built.card);
                let port = built
                    .card
                    .ports(place)
                    .find_map(|(port, lies)| (lies.distance(at) <= 2.0 * PORT).then_some(port));
                (port.is_some() || place.contains(at)).then_some((index, port))
            })
    }
}
