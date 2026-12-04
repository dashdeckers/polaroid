//! What is said of a thing while the cursor rests on it.

use iced::widget::{container, text, tooltip};
use iced::{Element, Widget};

use crate::theme::{self, extent, size, spacing};

/// Returns `content`, which says `says` over itself while the cursor rests on it, if anything.
pub fn told<'a, Message: 'a>(
    content: impl Widget<Message> + 'a,
    says: Option<&'a str>,
) -> Element<'a, Message> {
    let Some(says) = says else {
        return content.boxed();
    };
    let says = container(text(says).size(size::NOTE))
        .width(extent::L)
        .padding(spacing::S)
        .style(theme::container::tooltip);
    tooltip(content, says)
        .position(tooltip::Position::Top)
        .gap(spacing::XS)
        .boxed()
}
