//! What a right press is told by before anything takes it: the point it falls on.

use iced::advanced::layout::Layout;
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, Widget, mouse};
use iced::{Element, Event, Point, Rectangle, Renderer, Theme};

use crate::wrap::{Behaviour, wrap};

/// Returns `content`, which tells `on_aim` the point of every right press before it hears of the
/// press itself.
/// To all else it is `content`, tree and all.
pub fn aim<'a, Message: 'a>(
    content: impl Widget<Message, Theme, Renderer> + 'a,
    on_aim: fn(Point) -> Message,
) -> impl Widget<Message, Theme, Renderer> + 'a {
    wrap(content, Aim { on_aim })
}

/// What tells the point of a right press.
struct Aim<Message> {
    on_aim: fn(Point) -> Message,
}

impl<Message> Behaviour<Message> for Aim<Message> {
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
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) = event
            && let Some(at) = cursor.position()
        {
            shell.publish((self.on_aim)(at));
        }
        content.update(tree, event, layout, cursor, renderer, shell, viewport);
    }
}
