//! What is said of a thing while the cursor rests on it.

use iced::overlay::Side;
use iced::widget::{container, text, tooltip};
use iced::{Element, Shrink, Widget};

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
        // under it, where what is said of a fault, over it, is not hidden
        self.at(content, says.into(), Side::Bottom)
    }

    /// Returns the label `content` of a line, which says what the line is for as [`Help::of`]
    /// does, but beside itself, where the lines under it are read on.
    pub fn beside<'a, Message: 'a>(
        self,
        content: impl Widget<Message> + 'a,
        says: Option<&'a str>,
    ) -> Element<'a, Message> {
        self.at(content, says, Side::Left)
    }

    /// Returns `content`, which says `says` while help is on: on this side of itself, or where the
    /// most room is if it does not fit there.
    fn at<'a, Message: 'a>(
        self,
        content: impl Widget<Message> + 'a,
        says: Option<&'a str>,
        side: Side,
    ) -> Element<'a, Message> {
        let says = says.filter(|_| self.0);
        said(content, says, tooltip::Position::Auto { preference: side })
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
        let says = text(says).wrapping(text::Wrapping::WordOrGlyph);
        container(says.size(size::NOTE))
            .width(Shrink.max(extent::L))
            .padding(spacing::S)
            .style(theme::container::tooltip)
    });
    tooltip(content, says)
        .position(side)
        .gap(spacing::XS)
        .boxed()
}
