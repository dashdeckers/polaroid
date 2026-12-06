//! A card of a node: its tile, or the card laid open, and what happens on it.

mod controls;
mod form;
mod head;
mod open;
mod ports;
mod table;
mod tile;

use iced::widget::text::{Ellipsis, Wrapping};
use iced::widget::{Button, Container, Space, Text, container, row, space, text};
use iced::{Center, Element, Fill, FillPortion, Widget, padding};
use polaroid_core::{FrameId, Pointer};
use polaroid_edit::Edit;
use polaroid_iced::Help;
use polaroid_iced::table::Asked;
use polaroid_iced::theme::{self, font, size, spacing};
use polaroid_work::Ask;

use self::controls::kept;
pub use self::form::form;
use self::open::open;
use self::tile::tile;
use crate::theme::card::{CONTROL, LABEL};
use crate::theme::tile::{GAP, PLATE};
use crate::told::PAGE;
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
    /// This was typed into the field of the arg at the pointer, and makes the edit where it reads.
    Wrote(Pointer, String, Option<Edit>),
    /// The field that was typed into lost the focus.
    Left,
    /// Its table asked for this.
    Asked(Asked),
}

/// What a card has the editor do.
#[derive(Clone, Debug, PartialEq)]
pub enum Instruction {
    Edit(Edit),
    Ask(Ask),
}

/// What is typed into a field of a card and the file does not hold: of its id, or of an arg.
#[derive(Clone, Debug, PartialEq)]
pub struct Typing {
    pub key: Key,
    /// The arg the field is of; none for the field of the id.
    pub at: Option<Pointer>,
    pub text: String,
}

/// Takes in what happened on `card`, which is that of `key`: returns what the editor is to do.
pub fn update(
    typing: &mut Option<Typing>,
    key: Key,
    card: &Card,
    message: Message,
) -> Option<Instruction> {
    let typed = |at, text| Some(Typing { key, at, text });
    match message {
        Message::Edit(edit) => return Some(Instruction::Edit(edit)),
        // the rows in view that are not held are asked for, a page from the first of them
        Message::Asked(Asked::Rows(rows)) => {
            let frame = card
                .table
                .as_ref()?
                .frame
                .clone();
            return Some(Instruction::Ask(Ask::Rows {
                frame,
                from: rows.start,
                len: PAGE.max(rows.len()),
            }));
        }
        // a copy and the row of a plot come with later steps
        Message::Asked(_) => {}
        Message::Typed(text) => *typing = typed(None, text),
        Message::Wrote(at, text, edit) => {
            *typing = typed(Some(at), text);
            return edit.map(Instruction::Edit);
        }
        Message::Left => {
            *typing = typing
                .take()
                .filter(|typing| typing.key != key)
        }
        // what is typed stays in the field until it is left, also where the core refuses the id
        Message::Entered => {
            let id = typing
                .as_ref()
                .filter(|typing| typing.key == key && typing.at.is_none())?;
            let spot = card.spot.clone();
            let id = id.text.as_str();
            return Some(Instruction::Edit(Edit::RenameNode(spot, id.into())));
        }
    }
    None
}

/// Returns the view of `card`: laid open, with what is `typed` into a field of it, or as its tile.
pub fn view<'a>(
    card: &'a Card,
    typed: Option<&'a Typing>,
    frames: &'a [FrameId],
    help: Help,
) -> Element<'a, Message> {
    match card.is_open {
        true => open(card, typed, frames, help),
        false => tile(card, help),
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

/// Returns a line of an open card: `label` set in by `depth`, `control`, and `sign` or its room.
fn labelled<'a>(
    depth: usize,
    label: Element<'a, Message>,
    control: Element<'a, Message>,
    sign: Option<Button<'a, Message>>,
) -> Element<'a, Message> {
    row![
        container(label).width(FillPortion(LABEL)),
        container(control).width(FillPortion(CONTROL)),
        kept(sign),
    ]
    .padding(padding::left(depth as f32 * spacing::M))
    .spacing(GAP)
    .align_y(Center)
    .boxed()
}

/// Returns the name of the block of `card`, quietly, cut at its end.
fn block(card: &Card) -> Text<'_> {
    line(&card.block)
        .size(size::NOTE)
        .font(font::MONO)
        .style(theme::text::muted)
        .ellipsis(Ellipsis::End)
}
