//! The split as a widget of iced: its two parts laid beside each other, and its edge dragged.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Tree, tree};
use iced::advanced::{Renderer as _, Shell, Widget, mouse, overlay, renderer};
use iced::{Event, Fill, Length, Rectangle, Renderer, Size, Theme, Vector};

use super::{Split, State};
use crate::theme::Scheme;

impl<Message> widget::Meta for Split<'_, Message> {}

impl<Message> Widget<Message, Theme, Renderer> for Split<'_, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Fill, Fill)
    }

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
        tree.diff_children(&mut self.parts);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) {
        let size = limits.resolve(Fill, Fill, Size::ZERO);
        let state = tree
            .state
            .downcast_ref::<State>();
        let rooms = self.rooms(state.width, size.width);
        let parts = self
            .parts
            .iter_mut()
            .zip(&mut tree.children);
        for ((part, tree), (left, width)) in parts.zip(rooms) {
            let room = Size::new(width, size.height);
            part.layout(tree, renderer, &layout::Limits::new(room, room));
            tree.size = room;
            tree.translation = Vector::new(left, 0.0);
        }
        tree.size = size;
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        let hidden = self.hidden();
        operation.container(None, layout.bounds(), viewport);
        operation.traverse(&mut |operation| {
            self.parts
                .iter_mut()
                .zip(layout.iter_mut(&mut tree.children))
                .skip(hidden)
                .for_each(|(part, (layout, tree))| {
                    part.operate(tree, layout, viewport, renderer, operation);
                });
        });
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
        let bounds = layout.bounds();
        let is_on_edge = self
            .edge(tree, layout)
            .is_some_and(|edge| cursor.is_over(edge));
        let is_dragged = tree
            .state
            .downcast_ref::<State>()
            .is_dragged;
        // the parts see nothing of a drag of the edge
        if !is_dragged {
            let hidden = self.hidden();
            self.parts
                .iter_mut()
                .zip(layout.iter_mut(&mut tree.children))
                .skip(hidden)
                .for_each(|(part, (layout, tree))| {
                    part.update(tree, event, layout, cursor, renderer, shell, viewport);
                });
        }
        let state = tree
            .state
            .downcast_mut::<State>();
        match event {
            Event::Mouse(mouse::Event::CursorMoved { position }) if state.is_dragged => {
                state.width = Some(match self.is_right {
                    true => bounds.x + bounds.width - position.x,
                    false => position.x - bounds.x,
                });
                shell.invalidate_layout();
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) if state.is_lit != is_on_edge => {
                state.is_lit = is_on_edge;
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if state.is_dragged => {
                state.is_dragged = false;
            }
            // a press beside the edge is a part's if it took it, as a scrollbar there does
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if is_on_edge && !shell.is_event_captured() =>
            {
                state.is_dragged = true;
                shell.capture_event();
            }
            _ => return,
        }
        shell.request_redraw();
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
        let is_on_edge = self
            .edge(tree, layout)
            .is_some_and(|edge| cursor.is_over(edge));
        if state.is_dragged || is_on_edge {
            return mouse::Interaction::ResizingColumn;
        }
        self.parts
            .iter()
            .zip(layout.iter(&tree.children))
            .skip(self.hidden())
            .map(|(part, (layout, tree))| {
                part.mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .find(|interaction| *interaction != mouse::Interaction::None)
            .unwrap_or_default()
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
        let parts = self
            .parts
            .iter()
            .zip(layout.iter(&tree.children));
        for (part, (layout, tree)) in parts.skip(self.hidden()) {
            // each clipped to its own room, as a part may draw past it
            if let Some(clip) = layout
                .bounds()
                .intersection(viewport)
            {
                renderer.with_layer(clip, |renderer| {
                    part.draw(tree, renderer, theme, style, layout, cursor, &clip);
                });
            }
        }
        let state = tree
            .state
            .downcast_ref::<State>();
        let is_lit = state.is_dragged || state.is_lit;
        if let Some((bounds, color)) = self.line(tree, layout, is_lit, Scheme::of(theme)) {
            let quad = renderer::Quad {
                bounds,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, color);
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
        let hidden = self.hidden();
        self.parts
            .iter_mut()
            .zip(layout.iter_mut(&mut tree.children))
            .skip(hidden)
            .flat_map(|(part, (layout, tree))| {
                part.overlay(tree, layout, renderer, viewport, translation, window)
            })
            .collect()
    }
}
