//! A tile: its plate and its controls over the name of its block and its id.

use iced::widget::text::Ellipsis;
use iced::widget::{column, container, row};
use iced::{Element, Fill};
use polaroid_iced::theme::{self, spacing};
use polaroid_iced::{Help, told};

use super::controls::controls;
use super::{Message, block, line, plate};
use crate::Card;
use crate::theme::tile::{GAP, PAD};

/// Returns the tile of `card`, which says what is wrong with its node under a resting cursor.
pub fn tile(
    card: &Card,
    help: Help,
) -> Element<'_, Message> {
    let top = row![plate(), controls(card, help)].spacing(GAP);
    // an id is told from the next by how it ends as much as by how it starts
    let id = line(card.id.as_str()).ellipsis(Ellipsis::Middle);
    let tile = container(column![top, block(card), id].spacing(spacing::XXS))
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
