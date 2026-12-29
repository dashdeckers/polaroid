//! What is heard around a widget: every event, once the widget has had it.

use iced::advanced::layout::Layout;
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, Widget, mouse};
use iced::event::Status;
use iced::{Element, Event, Rectangle, Renderer, Theme, keyboard};

use crate::leave::is_focused;
use crate::wrap::{Behaviour, wrap};

/// Returns `content`, around which `heard` hears every event once `content` has had it: whether
/// something took it, and whether it is a key pressed while a widget of `content` has the focus.
/// What `heard` returns is told.
/// To all else it is `content`, tree and all.
pub fn hear<'a, Message: 'a>(
    content: impl Widget<Message, Theme, Renderer> + 'a,
    heard: fn(&Event, Status, bool) -> Option<Message>,
) -> impl Widget<Message, Theme, Renderer> + 'a {
    wrap(content, Hear { heard })
}

/// What hears the events of a widget.
struct Hear<Message> {
    heard: fn(&Event, Status, bool) -> Option<Message>,
}

impl<Message> Behaviour<Message> for Hear<Message> {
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
        // asked first, as a key that takes the focus from a field is still pressed in that field
        let is_typing = matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. }))
            && is_focused(content, tree, layout, viewport, renderer);
        content.update(tree, event, layout, cursor, renderer, shell, viewport);
        if let Some(told) = (self.heard)(event, shell.event_status(), is_typing) {
            shell.publish(told);
        }
    }
}
