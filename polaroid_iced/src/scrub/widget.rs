//! What is dragged up or down as a widget of iced: all is left to what it holds, but a drag.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Tree, tree};
use iced::advanced::{Shell, Widget, mouse, overlay, renderer};
use iced::{Event, Length, Rectangle, Renderer, Size, Theme, Vector, window};

use super::{Scrub, State};
use crate::theme::DRAG;

impl<Message> widget::Meta for Scrub<'_, Message> {}

impl<Message> Widget<Message, Theme, Renderer> for Scrub<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn diff(
        &mut self,
        tree: &mut Tree,
    ) {
        tree.diff_children(&mut self.content);
    }

    fn size(&self) -> Size<Length> {
        let [content] = &self.content;
        content.size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) {
        for (content, child) in self
            .content
            .iter_mut()
            .zip(&mut tree.children)
        {
            content.layout(child, renderer, limits);
            tree.size = child.size;
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        for (content, (layout, tree)) in self
            .content
            .iter_mut()
            .zip(layout.iter_mut(&mut tree.children))
        {
            content.operate(tree, layout, viewport, renderer, operation);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree
            .state
            .downcast_mut::<State>();
        // what it holds sees the release that ends a drag, as it saw the press
        if let Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) = event {
            *state = State {
                high: state.high,
                ..State::default()
            };
        }
        // and nothing of the drag itself
        if !state.is_dragged {
            for (content, (layout, tree)) in self
                .content
                .iter_mut()
                .zip(layout.iter_mut(&mut tree.children))
            {
                content.update(tree, event, layout, cursor, renderer, shell, viewport);
            }
        }
        let Some(on_scrub) = &self.on_scrub else {
            return;
        };
        let state = tree
            .state
            .downcast_mut::<State>();
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                state.is_pressed = cursor.is_over(layout.bounds());
                state.from = state.high;
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                let high = -position.y;
                state.high = Some(high);
                // a press before any move is dragged from where it is first moved to
                let from = *state
                    .from
                    .get_or_insert(high);
                let is_far = state.is_dragged || (high - from).abs() >= DRAG;
                if state.is_pressed && is_far {
                    state.is_dragged = true;
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let steps = state.steps(*now);
                if steps != 0 {
                    shell.publish(on_scrub(steps));
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let state = tree
            .state
            .downcast_ref::<State>();
        let shown = self
            .content
            .iter()
            .zip(layout.iter(&tree.children))
            .map(|(content, (layout, tree))| {
                content.mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .next()
            .unwrap_or_default();
        // what shows no cursor of its own shows that it is to be dragged
        let is_plain = shown == mouse::Interaction::default()
            && self
                .on_scrub
                .is_some()
            && cursor.is_over(layout.bounds());
        match state.is_dragged || is_plain {
            true => mouse::Interaction::ResizingVertically,
            false => shown,
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        for (content, (layout, tree)) in self
            .content
            .iter()
            .zip(layout.iter(&tree.children))
        {
            content.draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn overlay<'a>(
        &'a mut self,
        tree: &'a mut Tree,
        layout: Layout,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'a, Message, Theme, Renderer>> {
        self.content
            .iter_mut()
            .zip(layout.iter_mut(&mut tree.children))
            .flat_map(|(content, (layout, tree))| {
                content.overlay(tree, layout, renderer, viewport, translation, window)
            })
            .collect()
    }
}
