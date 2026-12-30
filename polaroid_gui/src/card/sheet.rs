//! The sheet of a note: what a note that lies closed is, in place of a tile.

use iced::widget::{container, space, text};
use iced::{Element, Fill, Size, Widget};
use polaroid_core::Document;
use polaroid_iced::theme::{self, size};
use polaroid_iced::told;

use super::{Message, tagged};
use crate::sheet::PAD;
use crate::{Card, Sheet};

/// Returns the sheet `shown` of `card`: its Typst as it was set, or why Typst refuses it, with no
/// plate, no id and no controls. It is tagged as a plate is, and says what is wrong with its node
/// under a resting cursor, as a tile does.
pub fn sheet<'a>(
    card: &'a Card,
    shown: &'a Sheet,
    document: &'a Document,
) -> Element<'a, Message> {
    let drawn = match &shown.set {
        Some(Ok(picture)) => picture.view(Size::new(shown.width, f32::INFINITY), false),
        Some(Err(why)) => text(why)
            .size(size::NOTE)
            .style(theme::text::error)
            .boxed(),
        None => space().boxed(),
    };
    let sheet = container(drawn)
        .padding(PAD)
        .width(Fill)
        .height(Fill)
        .style(theme::container::card);
    told(
        tagged(card, document, sheet),
        card.wrong
            .as_deref(),
    )
}
