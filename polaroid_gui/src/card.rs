//! A card of a node: its tile, or the card laid open, and what happens on it.

mod controls;
mod head;
mod open;
mod ports;
mod tile;

use iced::widget::text::{Ellipsis, Wrapping};
use iced::widget::{Container, Space, Text, container, space, text};
use iced::{Element, Fill};
use polaroid_core::FrameId;
use polaroid_edit::Edit;
use polaroid_iced::theme::{self, font, size};

use self::open::open;
use self::tile::tile;
use crate::theme::tile::PLATE;
use crate::{Card, Key};

/// What happens on a card.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// A person changed its node.
    Edit(Edit),
    /// This was typed into the field of its id.
    Typed(String),
    /// Enter was pressed in the field of its id.
    Entered,
    /// The field of its id lost the focus.
    Left,
}

/// What is typed into the field of an id, and the card it is of, until the field is left.
pub type Typing = Option<(Key, String)>;

/// Takes in what happened on `card`, which is that of `key`: returns the edit it makes, if any.
pub fn update(
    typing: &mut Typing,
    key: Key,
    card: &Card,
    message: Message,
) -> Option<Edit> {
    let is_typed = |(typed, _): &(Key, String)| *typed == key;
    match message {
        Message::Edit(edit) => return Some(edit),
        Message::Typed(text) => *typing = Some((key, text)),
        Message::Left => {
            *typing = typing
                .take()
                .filter(|typing| !is_typed(typing))
        }
        // what is typed stays in the field until it is left, also where the core refuses the id
        Message::Entered => {
            let (_, id) = typing
                .as_ref()
                .filter(|typing| is_typed(typing))?;
            let spot = card.spot.clone();
            return Some(Edit::RenameNode(spot, id.as_str().into()));
        }
    }
    None
}

/// Returns the view of `card`: laid open, with what is `typed` for its id, or as its tile.
pub fn view<'a>(
    card: &'a Card,
    typed: Option<&'a str>,
    frames: &'a [FrameId],
) -> Element<'a, Message> {
    match card.is_open {
        true => open(card, typed, frames),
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
