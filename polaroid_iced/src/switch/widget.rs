//! A switch as a widget of iced: its size, what its stops show, and its events.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Tree, tree};
use iced::advanced::{Shell, Widget, mouse, overlay, renderer};
use iced::{Animation, Event, Length, Rectangle, Renderer, Size, Theme, Vector};

use super::{INSET, State, Switch};
use crate::theme::{Scheme, control, motion, spacing};

impl<Message> widget::Meta for Switch<'_, Message> {}

impl<Message: Clone> Widget<Message, Theme, Renderer> for Switch<'_, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Fixed(control::M))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            slide: Animation::new(self.chosen as f32).duration(motion::SHORT),
            now: None,
            pressed: None,
            dragged: None,
            lit: None,
        })
    }

    fn diff(
        &mut self,
        tree: &mut Tree,
    ) {
        tree.diff_children(&mut self.contents);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        _limits: &layout::Limits,
    ) {
        let height = control::M - 2.0 * INSET;
        // every stop is as wide as what the widest shows, and what it shows fills it
        let loose = layout::Limits::new(Size::ZERO, Size::new(f32::INFINITY, height));
        let stops = self
            .contents
            .iter_mut()
            .zip(&mut tree.children);
        let widest = stops
            .map(|(content, tree)| {
                content.layout(tree, renderer, &loose);
                tree.size.width
            })
            .fold(0.0, f32::max);
        let cell = Size::new(widest + 2.0 * spacing::S, height);
        let stops = self
            .contents
            .iter_mut()
            .zip(&mut tree.children);
        for (index, (content, tree)) in stops.enumerate() {
            content.layout(tree, renderer, &layout::Limits::new(cell, cell));
            tree.size = cell;
            tree.translation = Vector::new(INSET + index as f32 * cell.width, INSET);
        }
        let stops = self.stops.len() as f32;
        tree.size = Size::new(stops * cell.width + 2.0 * INSET, control::M);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        operation.container(None, layout.bounds(), viewport);
        operation.traverse(&mut |operation| {
            self.contents
                .iter_mut()
                .zip(layout.iter_mut(&mut tree.children))
                .for_each(|(content, (layout, tree))| {
                    content.operate(tree, layout, viewport, renderer, operation);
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
        let is_dragged = tree
            .state
            .downcast_ref::<State>()
            .dragged
            .is_some();
        let is_release = matches!(event, Event::Mouse(mouse::Event::ButtonReleased(_)));
        // what the stops show sees nothing of a drag of the thumb, but the release that ends it
        if !is_dragged || is_release {
            self.contents
                .iter_mut()
                .zip(layout.iter_mut(&mut tree.children))
                .for_each(|(content, (layout, tree))| {
                    content.update(tree, event, layout, cursor, renderer, shell, viewport);
                });
        }
        let state = tree
            .state
            .downcast_mut::<State>();
        self.react(state, event, layout.bounds(), cursor, shell);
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
        if state
            .dragged
            .is_some()
        {
            return mouse::Interaction::Grabbing;
        }
        let under = self.stop_under(layout.bounds(), cursor);
        let is_pressed = |stop: usize| {
            let stop = self.stops.get(stop);
            stop.is_some_and(|stop| {
                stop.on_press
                    .is_some()
            })
        };
        if under.is_some_and(|stop| stop != self.chosen || is_pressed(stop)) {
            return mouse::Interaction::Pointer;
        }
        // what a stop shows may say how it is dragged, as a number is
        self.contents
            .iter()
            .zip(layout.iter(&tree.children))
            .map(|(content, (layout, tree))| {
                content.mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .find(|interaction| *interaction != mouse::Interaction::None)
            .unwrap_or_default()
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree
            .state
            .downcast_ref::<State>();
        let scheme = Scheme::of(theme);
        let under = self.stop_under(bounds, cursor);
        self.paint(state, renderer, scheme, bounds, under);
        let at = self.at(state, bounds);
        let stops = self
            .contents
            .iter()
            .zip(layout.iter(&tree.children));
        for (stop, (content, (layout, tree))) in stops.enumerate() {
            let written = renderer::Style {
                text_color: self.written(scheme, stop, at, under == Some(stop)),
            };
            content.draw(tree, renderer, theme, &written, layout, cursor, viewport);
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
        self.contents
            .iter_mut()
            .zip(layout.iter_mut(&mut tree.children))
            .flat_map(|(content, (layout, tree))| {
                content.overlay(tree, layout, renderer, viewport, translation, window)
            })
            .collect()
    }
}
