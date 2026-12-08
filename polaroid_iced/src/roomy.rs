//! A pick whose menu is wider than itself, so that what it offers is read whole.
//!
//! WORKAROUND, to look at whenever iced is updated: at the pinned revision `98bd48f` a pick
//! list opens its menu as wide as itself (`overlay` in `widget/src/pick_list.rs`) and has no way
//! to be told another width. `roomy` hands the pick a wider layout where it opens its menu,
//! and is the pick to all else. Once iced takes a width for the menu, this file goes.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Tree, tree};
use iced::advanced::{Shell, Widget, mouse, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector};

/// Returns `pick`, whose menu is `width` wide where the pick itself is narrower.
pub fn roomy<'a, Message: 'a>(
    pick: impl Widget<Message, Theme, Renderer> + 'a,
    width: f32,
) -> Roomy<'a, Message> {
    Roomy {
        pick: pick._boxed(),
        width,
    }
}

/// A pick, and how wide its menu is at the least; to all else it is the pick, tree and all.
pub struct Roomy<'a, Message> {
    pick: Element<'a, Message>,
    width: f32,
}

impl<Message> widget::Meta for Roomy<'_, Message> {}

impl<Message> Widget<Message, Theme, Renderer> for Roomy<'_, Message> {
    fn size(&self) -> Size<Length> {
        self.pick.size()
    }

    fn tag(&self) -> tree::Tag {
        self.pick.tag()
    }

    fn state(&self) -> tree::State {
        self.pick.state()
    }

    fn diff(
        &mut self,
        tree: &mut Tree,
    ) {
        self.pick.diff(tree);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) {
        self.pick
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
        self.pick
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
        self.pick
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
        self.pick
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
        self.pick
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
        // the pick makes its menu as wide as it is told it lies
        let bounds = layout.bounds();
        let width = self
            .width
            .max(bounds.width);
        let layout = Layout::new(Size::new(width, bounds.height)).move_to(bounds.position());
        self.pick
            .overlay(tree, layout, renderer, viewport, translation, window)
    }
}
