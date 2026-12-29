//! What is said of a thing while the cursor rests on it.

use iced::widget::{container, text, tooltip};
use iced::{Element, Widget};

use crate::theme::{self, extent, size, spacing};

/// Returns `content`, which says `says` over itself while the cursor rests on it, if anything.
pub fn told<'a, Message: 'a>(
    content: impl Widget<Message> + 'a,
    says: Option<impl text::IntoFragment<'a>>,
) -> Element<'a, Message> {
    said(content, says, tooltip::Position::Top)
}

/// Whether everything says what it is for while the cursor rests on it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Help(pub bool);

impl Help {
    /// Returns `content`, which says what it is for while help is on, if anything is said of it.
    pub fn of<'a, Message: 'a>(
        self,
        content: impl Widget<Message> + 'a,
        says: impl Into<Option<&'a str>>,
    ) -> Element<'a, Message> {
        let says = says
            .into()
            .filter(|_| self.0);
        // under it, where what is said of a fault, over it, is not hidden
        said(content, says, tooltip::Position::Bottom)
    }
}

/// Returns `content`, which says `says` on this side of itself while the cursor rests on it, and
/// keeps what it holds, as the focus of a field, when that comes or goes.
fn said<'a, Message: 'a>(
    content: impl Widget<Message> + 'a,
    says: Option<impl text::IntoFragment<'a>>,
    side: tooltip::Position,
) -> Element<'a, Message> {
    let says = says.map(|says| {
        container(text(says).size(size::NOTE))
            .width(extent::L)
            .padding(spacing::S)
            .style(theme::container::tooltip)
    });
    tooltip(content, says)
        .position(side)
        .gap(spacing::XS)
        .boxed()
}
