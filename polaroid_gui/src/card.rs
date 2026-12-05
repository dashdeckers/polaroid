//! A card of a node: its tile, or the card laid open; both tell edits of its node.

mod controls;
mod open;
mod tile;

use iced::widget::text::{Ellipsis, Wrapping};
use iced::widget::{Container, Space, Text, container, space, text};
use iced::{Element, Fill};
use polaroid_edit::Edit;
use polaroid_iced::theme::{self, font, size};

use self::open::open;
use self::tile::tile;
use crate::Card;
use crate::theme::tile::PLATE;

/// Returns the view of `card`: laid open, or as its tile.
pub fn view(card: &Card) -> Element<'_, Edit> {
    match card.is_open {
        true => open(card),
        false => tile(card),
    }
}

/// Returns the plate of a card, which stands at the same place on its tile and laid open.
fn plate() -> Container<'static, Space> {
    container(space())
        .width(PLATE.width)
        .height(PLATE.height)
        .style(theme::container::section)
}

/// Returns one line of `written` that is cut short, as the name of a block and an id are.
fn line(written: &str) -> Text<'_> {
    text(written)
        .width(Fill)
        .wrapping(Wrapping::None)
}

/// Returns the name of the block of `card`, quietly, cut at its end.
fn block(card: &Card) -> Text<'_> {
    line(&card.block)
        .size(size::NOTE)
        .font(font::MONO)
        .style(theme::text::muted)
        .ellipsis(Ellipsis::End)
}

/// Returns the id of `card`, cut in its middle: an id is told by how it ends as by how it starts.
fn id(card: &Card) -> Text<'_> {
    line(card.id.as_str()).ellipsis(Ellipsis::Middle)
}
