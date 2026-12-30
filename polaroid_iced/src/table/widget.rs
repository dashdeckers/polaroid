//! The table as a widget: it fills what it is given, and keeps its view from one draw to the next.

use iced::advanced::layout::{Layout, Limits};
use iced::advanced::renderer::Style;
use iced::advanced::widget::{Meta, Operation, Tree, tree};
use iced::advanced::{Shell, Widget};
use iced::event::Status;
use iced::widget::Action;
use iced::{Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse};

use super::{Asked, Table, View};

impl Meta for Table<'_> {}

impl Widget<Asked, Theme, Renderer> for Table<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<View>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(View::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        _renderer: &Renderer,
        limits: &Limits,
    ) {
        tree.size = limits.resolve(Length::Fill, Length::Fill, Size::ZERO);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        _viewport: &Rectangle,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let view = tree
            .state
            .downcast_mut::<View>();
        operation.focusable(None, layout.bounds(), view);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        shell: &mut Shell<'_, Asked>,
        _viewport: &Rectangle,
    ) {
        let view = tree
            .state
            .downcast_mut::<View>();
        if view.of != self.key {
            *view = View {
                of: self.key,
                modifiers: view.modifiers,
                ..View::default()
            };
        }
        let bounds = layout.bounds();
        let body = self.body(view, bounds.size());
        // the rows of the same frame may be fewer than those it was scrolled over
        self.scroll(view, body, Vector::ZERO);
        let action = self
            .react(view, event, bounds, body, cursor)
            .or_else(|| {
                self.lacks(view, body)
                    .map(Action::publish)
            });
        let (asked, redraw, status) = action
            .unwrap_or_default()
            .into_inner();
        shell.request_redraw_at(redraw);
        if let Some(asked) = asked {
            shell.publish(asked);
        }
        if status == Status::Captured {
            shell.capture_event();
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &Style,
        layout: Layout,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        // a view of another table, which no event has made this one's yet, is not drawn from
        let fresh = View::default();
        let view = tree
            .state
            .downcast_ref::<View>();
        let view = match view.of == self.key {
            true => view,
            false => &fresh,
        };
        self.paint(view, renderer, theme, layout.bounds());
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        match cursor.is_over(layout.bounds()) {
            true => mouse::Interaction::Cell,
            false => mouse::Interaction::None,
        }
    }
}
