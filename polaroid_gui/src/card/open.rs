//! A card laid open: its plate and controls where its tile has them, and its head beside them.

use iced::widget::{column, container, row, text};
use iced::{Center, Element, Fill, Widget};
use polaroid_edit::Edit;
use polaroid_iced::theme::{self, size, spacing};
use polaroid_iced::{Sign, signed};

use super::controls::controls;
use super::{block, id, plate};
use crate::Card;
use crate::theme::tile::{GAP, PAD};

/// Returns `card` laid open: its id and the cross that removes its node, and what is wrong.
pub fn open(card: &Card) -> Element<'_, Edit> {
    let list = card
        .spot
        .list
        .clone();
    let cross = signed(Sign::Cross, false).on_press(Edit::Remove(list, vec![card.spot.at]));
    let head = row![id(card), cross]
        .spacing(GAP)
        .align_y(Center);
    let top = row![
        plate(),
        controls(card),
        column![head, block(card)].spacing(spacing::XXS)
    ]
    .spacing(GAP);
    let wrong = card
        .wrong
        .as_deref()
        .unwrap_or_default();
    let wrong = text(wrong)
        .size(size::NOTE)
        .style(theme::text::error);
    container(column![top, wrong].spacing(GAP))
        .padding(PAD)
        .width(Fill)
        .height(Fill)
        .style(theme::container::card)
        .boxed()
}
