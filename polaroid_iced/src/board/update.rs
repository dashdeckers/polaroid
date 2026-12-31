//! What a board makes of an event: a press selects and raises its card, then the cards see it, and
//! what none of them took is a gesture.

use std::hash::Hash;

use iced::advanced::layout::Layout;
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, Widget, mouse};
use iced::keyboard::key::Named;
use iced::{Event, Rectangle, Renderer, Size, keyboard, touch, window};

use super::Board;
use super::card::{Hit, Spot};
use super::scaled::seen;
use super::state::{State, rotate};
use crate::theme::DRAG;

impl<Key, Message> Board<'_, Key, Message>
where
    Key: Clone + Eq + Hash + 'static,
{
    /// Selects and raises the card of a press, gives `event` to the cards in view, then makes of it
    /// what no card took.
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
        // the view it takes for itself is told once, and held until the window gives it
        if let (None, Some(on_view)) = (self.view, &self.on_view) {
            let view = self.given(bounds.size());
            shell.publish(on_view(view));
            self.view = Some(view);
        }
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
                (state.gesture, state.stack, state.picked) = (None, None, None);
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
            .view(self.given(bounds.size()))
            .onto(bounds.position());
        let mut hit = self
            .hit(state, cursor * onto.inverse(), bounds.size())
            .filter(|_| cursor.is_over(bounds));
        // a press off its ports is the card's first, whatever takes it: it is selected and raised
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event
            && let (Some(pressed), Some((index, spot))) = (cursor.position(), hit)
            && !matches!(spot, Spot::Port(_))
            && let Some((card, _)) = self.on(hit)
        {
            let is_added = state
                .modifiers
                .shift();
            match card.is_selected {
                true if is_added => {}
                true => state.picked = Some((card.key.clone(), pressed)),
                false => self.select(shell, |other| {
                    other.key == card.key || is_added && other.is_selected
                }),
            }
            state.raise(index);
            rotate(&mut self.built, index);
            rotate(&mut tree.children, index);
            hit = Some((self.built.len() - 1, spot));
            shell.request_redraw();
        }
        // the wheel is a selected card's own, but with Ctrl it pans, and during a gesture it zooms
        if !is_wheel
            || is_free
                && !state
                    .modifiers
                    .command()
                && self
                    .on(hit)
                    .is_some_and(|(card, _)| card.is_selected)
        {
            for (index, (built, tree)) in self
                .built
                .iter_mut()
                .zip(&mut tree.children)
                .enumerate()
            {
                let inverse = state
                    .within(&built.card, onto)
                    .inverse();
                let (event, viewport) = (seen(event, inverse), *viewport * inverse);
                let local = cursor * inverse;
                // the top card under the cursor alone sees it, on what it holds and in no gesture
                let cursor = match is_free && hit == Some((index, Spot::Held)) {
                    true => local,
                    false => local.obstruct(),
                };
                let layout = Layout::new(tree.size);
                built
                    .content
                    .update(tree, &event, layout, cursor, renderer, shell, &viewport);
            }
        }
        // let go where it was pressed, one of several selected is selected alone
        if let Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) = event
            && let Some((key, pressed)) = state.picked.take()
            && cursor
                .position()
                .is_some_and(|at| at.distance(pressed) < DRAG)
        {
            self.select(shell, |card| card.key == key);
        }
        let is_let_go = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerLifted { .. })
        );
        if let Some(on_release) = &self.on_release
            && is_let_go
        {
            let card = self
                .on(hit)
                .map(|(card, _)| card.key.clone());
            let over = cursor
                .position_in(bounds)
                .map(|at| (at, card));
            shell.publish(on_release(over));
        }
        self.act(tree, event, bounds, cursor, hit, shell);
        self.resize(tree, renderer);
    }

    /// Returns which of the cards in view is the top one under the cursor, and where on it.
    pub(super) fn hit(
        &self,
        state: &State<Key>,
        local: mouse::Cursor,
        size: Size,
    ) -> Option<Hit> {
        let (at, view) = (local.position()?, state.view(self.given(size)));
        self.built
            .iter()
            .enumerate()
            .rev()
            .find_map(|(index, built)| {
                let spot = built
                    .card
                    .spot(state.place(&built.card), at, view.zoom)?;
                Some((index, spot))
            })
    }
}
