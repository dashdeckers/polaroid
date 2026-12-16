//! Layers that hear every event: one that something else took is still handed down them.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Tree, tree};
use iced::advanced::{Shell, Widget, mouse, overlay, renderer, shell};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector};

/// Returns `layered`, which is handed every event as one that nothing has taken yet.
pub fn apart<'a, Message: 'a>(
    layered: impl Widget<Message, Theme, Renderer> + 'a
) -> Apart<'a, Message> {
    Apart {
        layered: layered._boxed(),
    }
}

/// What lies in layers; to all but the events taken before it, it is that, tree and all.
pub struct Apart<'a, Message> {
    layered: Element<'a, Message>,
}

impl<Message> widget::Meta for Apart<'_, Message> {}

impl<Message> Widget<Message, Theme, Renderer> for Apart<'_, Message> {
    fn size(&self) -> Size<Length> {
        self.layered.size()
    }

    fn tag(&self) -> tree::Tag {
        self.layered.tag()
    }

    fn state(&self) -> tree::State {
        self.layered.state()
    }

    fn diff(
        &mut self,
        tree: &mut Tree,
    ) {
        self.layered
            .diff(tree);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) {
        self.layered
            .layout(tree, renderer, limits);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.layered
            .operate(tree, layout, viewport, renderer, operation);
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
        // iced's stack hands an event no further down once it is taken, by whatever took it
        let mut told = shell::Bus::new();
        let mut within = shell.local(&mut told);
        self.layered
            .update(tree, event, layout, cursor, renderer, &mut within, viewport);
        shell.merge(within, |message| message);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.layered
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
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
        self.layered
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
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
        self.layered
            .overlay(tree, layout, renderer, viewport, translation, window)
    }
}
