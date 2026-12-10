//! What scrolls and holds the wheel: turned over it, the wheel is never what it lies on.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Tree, tree};
use iced::advanced::{Shell, Widget, mouse, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector};

/// Returns `scrolled`, which takes the wheel turned over it while it has more than is in view.
pub fn hold<'a, Message: 'a>(
    scrolled: impl Widget<Message, Theme, Renderer> + 'a
) -> Hold<'a, Message> {
    Hold {
        scrolled: scrolled._boxed(),
    }
}

/// What scrolls; to all but the wheel it is that, tree and all.
pub struct Hold<'a, Message> {
    scrolled: Element<'a, Message>,
}

impl<Message> widget::Meta for Hold<'_, Message> {}

impl<Message> Widget<Message, Theme, Renderer> for Hold<'_, Message> {
    fn size(&self) -> Size<Length> {
        self.scrolled.size()
    }

    fn tag(&self) -> tree::Tag {
        self.scrolled.tag()
    }

    fn state(&self) -> tree::State {
        self.scrolled
            .state()
    }

    fn diff(
        &mut self,
        tree: &mut Tree,
    ) {
        self.scrolled
            .diff(tree);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) {
        self.scrolled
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
        self.scrolled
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
        self.scrolled
            .update(tree, event, layout, cursor, renderer, shell, viewport);
        let seen = layout.size();
        let is_more =
            |inner: &Tree| inner.size.width > seen.width || inner.size.height > seen.height;
        // iced's scrollable leaves the wheel at its end once it has lain still
        if matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. }))
            && cursor.is_over(layout.bounds())
            && tree
                .children
                .iter()
                .any(is_more)
        {
            shell.capture_event();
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
        self.scrolled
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
        self.scrolled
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
        self.scrolled
            .overlay(tree, layout, renderer, viewport, translation, window)
    }
}
