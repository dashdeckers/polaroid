//! What a press on a thing tells, and tells at the press.

use iced::widget::{MouseArea, mouse_area};
use iced::{Element, Widget, mouse};

/// Returns `content` as what is pressed: a press of the left button on it tells `on_press` at
/// once, where a button tells when it is let go, and a second press in a row tells `on_twice`
/// after that. A press that is told is taken: what `content` lies on hears nothing of it.
pub fn pressed<'a, Message, W>(
    content: W,
    on_press: impl Into<Option<Message>>,
    on_twice: impl Into<Option<Message>>,
) -> MouseArea<'a, Message, W> {
    let area = mouse_area(content);
    let area = match on_press.into() {
        Some(on_press) => area.on_press(on_press),
        None => area,
    };
    match on_twice.into() {
        Some(on_twice) => area.on_double_click(on_twice),
        None => area,
    }
}

/// Returns `content` as a handle, by which something is lifted: what is pressed, which tells
/// `lifts` and `opens`, under the hand that grabs where `content` shows no pointer of its own.
pub fn handle<'a, Message: Clone + 'a>(
    content: impl Widget<Message> + 'a,
    lifts: Message,
    opens: impl Into<Option<Message>>,
) -> Element<'a, Message> {
    pressed(content, lifts, opens)
        .interaction(mouse::Interaction::Grab)
        .boxed()
}

/// Returns `content`, a press of the right button on which tells `on_press` and is taken.
pub fn right_pressed<'a, Message: Clone + 'a>(
    content: impl Widget<Message> + 'a,
    on_press: Message,
) -> Element<'a, Message> {
    mouse_area(content)
        .on_right_press(on_press)
        .boxed()
}
