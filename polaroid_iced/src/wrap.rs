//! A widget that is wrapped, and what is done in its place: all else is passed on to it.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Tree, tree};
use iced::advanced::{Shell, Widget, mouse, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector};

/// Returns `content`, which does what `behaviour` writes anew and is itself to all else, tree
/// and all.
pub(crate) fn wrap<'a, Message: 'a, B>(
    content: impl Widget<Message, Theme, Renderer> + 'a,
    behaviour: B,
) -> Wrap<'a, Message, B> {
    Wrap {
        content: content._boxed(),
        behaviour,
    }
}

/// A widget, and what is done in place of it; to all else it is the widget, tree and all.
pub(crate) struct Wrap<'a, Message, B> {
    content: Element<'a, Message>,
    behaviour: B,
}

/// What is done in place of a widget that is wrapped. Each function is the one of that name
/// of iced's `Widget`, handed `content` before all that one is given, and passes on to
/// `content` until a behaviour writes it anew.
pub(crate) trait Behaviour<Message> {
    /// Hands `event` to `content`.
    #[expect(
        clippy::too_many_arguments,
        reason = "all that `Widget::update` is given, and what is wrapped"
    )]
    fn update(
        &mut self,
        content: &mut Element<'_, Message>,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        content.update(tree, event, layout, cursor, renderer, shell, viewport);
    }

    /// Returns the pointer `content` shows.
    fn mouse_interaction(
        &self,
        content: &Element<'_, Message>,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        content.mouse_interaction(tree, layout, cursor, viewport, renderer)
    }
}

impl<Message, B> widget::Meta for Wrap<'_, Message, B> {}

impl<Message, B: Behaviour<Message>> Widget<Message, Theme, Renderer> for Wrap<'_, Message, B> {
    fn size(&self) -> Size<Length> {
        self.content.size()
    }

    fn tag(&self) -> tree::Tag {
        self.content.tag()
    }

    fn state(&self) -> tree::State {
        self.content.state()
    }

    fn diff(
        &mut self,
        tree: &mut Tree,
    ) {
        self.content
            .diff(tree);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) {
        self.content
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
        self.content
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
        self.behaviour
            .update(
                &mut self.content,
                tree,
                event,
                layout,
                cursor,
                renderer,
                shell,
                viewport,
            );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.behaviour
            .mouse_interaction(&self.content, tree, layout, cursor, viewport, renderer)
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
        self.content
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
        self.content
            .overlay(tree, layout, renderer, viewport, translation, window)
    }
}
