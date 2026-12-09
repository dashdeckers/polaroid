//! A widget under another pointer than its own, where it shows one.
//!
//! WORKAROUND, to look at whenever iced is updated: at the pinned revision `98bd48f` a slider
//! shows the hand that grabs (`mouse_interaction` in `widget/src/slider.rs`) and cannot be told
//! another pointer, and on a board that hand is the pointer of a card that is dragged.
//! `pointing` is the widget to all else. Once iced takes a pointer for a slider, this file goes.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Tree, tree};
use iced::advanced::{Shell, Widget, mouse, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector};

/// Returns `content`, which shows the pointer `shown` wherever it would show one of its own.
pub fn pointing<'a, Message: 'a>(
    content: impl Widget<Message, Theme, Renderer> + 'a,
    shown: mouse::Interaction,
) -> Pointing<'a, Message> {
    Pointing {
        content: content._boxed(),
        shown,
    }
}

/// A widget, and the pointer it shows; to all else it is the widget, tree and all.
pub struct Pointing<'a, Message> {
    content: Element<'a, Message>,
    shown: mouse::Interaction,
}

impl<Message> widget::Meta for Pointing<'_, Message> {}

impl<Message> Widget<Message, Theme, Renderer> for Pointing<'_, Message> {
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
        self.content
            .update(tree, event, layout, cursor, renderer, shell, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let own = self
            .content
            .mouse_interaction(tree, layout, cursor, viewport, renderer);
        match own {
            mouse::Interaction::None => own,
            _ => self.shown,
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
