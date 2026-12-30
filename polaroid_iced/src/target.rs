//! What something that is carried is let go on.

use iced::widget::mouse_area;
use iced::{Element, Widget};

/// Returns `content` as a target: it tells `on_over` while the pointer moves over it, and
/// `on_drop` when the button is let go over it, each if there is one. Neither is taken: a target
/// around this one tells too, after it. Whatever it tells, it is the same widget: what `content`
/// holds is kept when something is lifted or let go.
pub fn target<'a, Message: Clone + 'a>(
    content: impl Widget<Message> + 'a,
    on_over: Option<Message>,
    on_drop: Option<Message>,
) -> Element<'a, Message> {
    let area = mouse_area(content);
    let area = match on_over {
        Some(on_over) => area.on_move(move |_| on_over.clone()),
        None => area,
    };
    match on_drop {
        Some(on_drop) => area
            .on_release(on_drop)
            .boxed(),
        None => area.boxed(),
    }
}
