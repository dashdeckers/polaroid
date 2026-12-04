//! A tile: its plate over the name of its block and its id.

use iced::widget::text::{Ellipsis, Wrapping};
use iced::widget::{column, container, space, text};
use iced::{Element, Fill};
use polaroid_iced::theme::{self, font, size, spacing};
use polaroid_iced::told;

use crate::Card;
use crate::theme::tile::{PAD, PLATE};

/// Returns the tile of `card`, which says what is wrong with its node under a resting cursor.
pub fn tile<'a, Message: 'a>(card: &'a Card) -> Element<'a, Message> {
    let line = |written: &'a str| {
        text(written)
            .width(Fill)
            .wrapping(Wrapping::None)
    };
    let plate = container(space())
        .width(PLATE.width)
        .height(PLATE.height)
        .style(theme::container::section);
    let block = line(&card.block)
        .size(size::NOTE)
        .font(font::MONO)
        .style(theme::text::muted)
        .ellipsis(Ellipsis::End);
    // an id is told from the next by how it ends as much as by how it starts
    let id = line(card.id.as_str()).ellipsis(Ellipsis::Middle);
    let tile = container(column![plate, block, id].spacing(spacing::XXS))
        .padding(PAD)
        .width(Fill)
        .height(Fill)
        .style(theme::container::card);
    told(
        tile,
        card.wrong
            .as_deref(),
    )
}
