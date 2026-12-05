//! A tile: its plate and its controls over the name of its block and its id.

use iced::widget::{column, container, row};
use iced::{Element, Fill};
use polaroid_edit::Edit;
use polaroid_iced::theme::{self, spacing};
use polaroid_iced::told;

use super::controls::controls;
use super::{block, id, plate};
use crate::Card;
use crate::theme::tile::{GAP, PAD};

/// Returns the tile of `card`, which says what is wrong with its node under a resting cursor.
pub fn tile(card: &Card) -> Element<'_, Edit> {
    let top = row![plate(), controls(card)].spacing(GAP);
    let tile = container(column![top, block(card), id(card)].spacing(spacing::XXS))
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
