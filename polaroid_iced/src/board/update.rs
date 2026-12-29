//! What a board makes of an event: its cards see it first, then what none took is a gesture.

use std::hash::Hash;

use iced::advanced::layout::Layout;
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, Widget, mouse};
use iced::keyboard::key::Named;
use iced::{Event, Rectangle, Renderer, keyboard, window};

use super::Board;
use super::card::{Hit, Spot};
use super::scaled::seen;
use super::state::State;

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
            // Escape and the window left end a gesture, and a press one that lost its release
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(Named::Escape),
                ..
            })
            | Event::Window(window::Event::Unfocused)
            | Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                (state.gesture, state.stack) = (None, None);
                self.string(state);
                shell.request_redraw();
            }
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
                // the top card under the cursor alone sees it, on what it holds and in no gesture
                let cursor = match is_free && hit == Some((index, Spot::Held)) {
                    true => local,
                    false => local.obstruct(),
                };
                let layout = state.laid(&built.card, tree);
                built
                    .content
                    .update(tree, &event, layout, cursor, renderer, shell, &viewport);
            }
        }
        if let (Some(on_hover), Event::Mouse(mouse::Event::CursorMoved { .. })) =
            (&self.on_hover, event)
        {
            let card = self
                .on(hit)
                .map(|(card, _)| card.key.clone());
            let over = cursor
                .position_in(bounds)
                .map(|at| (at, card));
            shell.publish(on_hover(over));
        }
        self.act(tree, event, bounds, cursor, hit, shell);
        self.resize(tree, renderer);
    }

    /// Returns which of the cards in view is the top one under the cursor, and where on it.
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
                let spot = built
                    .card
                    .spot(state.place(&built.card), at)?;
                Some((index, spot))
            })
    }
}
