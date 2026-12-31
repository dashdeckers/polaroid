//! A card of a node: its tile, or the card laid open, and what happens on it.

pub mod chain;
mod controls;
pub(crate) mod form;
pub mod gallery;
mod head;
mod open;
mod ports;
pub mod rail;
mod sheet;
mod table;
mod tile;

use iced::widget::text::{Ellipsis, IntoFragment, Wrapping};
use iced::widget::{Text, container, row, space, stack, text};
use iced::{Center, Element, Fill, FillPortion, Size, Widget, padding};
use polaroid_core::{Document, FrameId, Name, Pointer};
use polaroid_edit::Edit;
use polaroid_iced::table::Asked;
use polaroid_iced::theme::{self, font, size, spacing};
use polaroid_iced::{Help, icon, right_pressed};
use polaroid_work::Ask;

use self::controls::{badge, kept};
pub use self::form::{Looks, form};
use self::open::open;
pub use self::open::{BESIDE, room};
use self::sheet::sheet;
use self::tile::tile;
use crate::tags::{self, Carrier};
use crate::theme::card::{CONTROL, LABEL};
use crate::theme::tile::{GAP, ICON, PLATE};
use crate::told::PAGE;
use crate::{Card, Key, Of, Turn, carry};

/// What happens on a card.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// A person changed its node.
    Edit(Edit),
    /// This frame of it is kept from now, or let go.
    Keep(FrameId, bool),
    /// The badge of its stack was pressed, for the next card to come up: the editor's to do.
    Raise,
    /// The badge of its stack was pressed twice, for its cards to be laid apart: the editor's.
    Spread,
    /// This happened on its gallery, which is the editor's to take in.
    Gallery(gallery::Message),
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
    /// Its plate took a right press, for the picker of its tags: the editor's to open.
    Tag,
    /// This is chosen of a line of its form, or no more, which is the editor's to take in.
    Fold(Of, Turn, bool),
    /// This happened to how a chain of it is drawn, which is the editor's to take in too.
    Chain(chain::Message),
    /// This was told in the call this way where it is laid out, and chooses it laid out: the
    /// editor's to take in, before what was told.
    Laid(chain::Way, Box<Self>),
    /// This happened to what the cursor carries, which is the editor's as well.
    Carry(carry::Message),
    /// The pill of this name was pressed twice, for the sidebar to lay its entry open: the
    /// editor's to do.
    Open(Name),
}

/// What a card has the editor do.
#[derive(Clone, Debug, PartialEq)]
pub enum Instruction {
    Edit(Edit),
    Keep(FrameId, bool),
    Ask(Ask),
}

/// What is typed into a field of a card and the file does not hold: of its id, or of an arg.
#[derive(Clone, Debug, PartialEq)]
pub struct Typing {
    pub key: Key,
    /// The arg the field is of; none for the field of the id.
    pub at: Option<Pointer>,
    pub text: String,
    /// The edit that an id typed waits to make, until Enter or until its field is left.
    pub edit: Option<Edit>,
}

/// Takes in what happened on `card`, which is that of `key`: returns what the editor is to do.
pub fn update(
    typing: &mut Option<Typing>,
    key: Key,
    card: &Card,
    message: Message,
) -> Option<Instruction> {
    let typed = |at, text, edit| {
        Some(Typing {
            key,
            at,
            text,
            edit,
        })
    };
    match message {
        Message::Edit(edit) => return Some(Instruction::Edit(edit)),
        Message::Keep(frame, is_kept) => return Some(Instruction::Keep(frame, is_kept)),
        Message::Asked(Asked::Rows(rows)) => {
            let frame = card
                .table
                .as_ref()?
                .frame
                .clone();
            return Some(Instruction::Ask(Ask::Rows {
                frame,
                from: rows
                    .start
                    .saturating_sub(PAGE / 2),
                len: rows.len() + PAGE,
            }));
        }
        Message::Asked(Asked::Copy { rows, columns }) => {
            let table = card
                .table
                .as_ref()?;
            let columns = table
                .columns
                .get(columns)?
                .iter()
                .map(|(name, ..)| name.clone())
                .collect();
            return Some(Instruction::Ask(Ask::Copy {
                frame: table.frame.clone(),
                rows,
                columns,
            }));
        }
        Message::Asked(Asked::Row(_))
        | Message::Tag
        | Message::Chain(_)
        | Message::Laid(..)
        | Message::Fold(..)
        | Message::Carry(_)
        | Message::Open(_)
        | Message::Raise
        | Message::Spread
        | Message::Gallery(_) => {}
        Message::Typed(text) => {
            let edit = (text != card.id.as_str())
                .then(|| Edit::RenameNode(card.spot.clone(), text.as_str().into()));
            *typing = typed(None, text, edit);
        }
        Message::Wrote(at, text, edit) => {
            *typing = typed(Some(at), text, None);
            return edit.map(Instruction::Edit);
        }
        // what is typed stays in the field until it is left, also where the id is refused
        Message::Entered => {
            return typing
                .as_mut()
                .filter(|typing| typing.key == key)?
                .edit
                .take()
                .map(Instruction::Edit);
        }
        Message::Left => {
            return typing
                .take_if(|typing| typing.key == key)?
                .edit
                .map(Instruction::Edit);
        }
    }
    None
}

/// Returns the view of `card`: laid open, with what is `typed` into a field of it, or as its tile.
pub fn view<'a>(
    card: &'a Card,
    typed: Option<&'a Typing>,
    frames: &'a [FrameId],
    document: &'a Document,
    chain: chain::Chains<'a>,
    carry: &'a carry::State,
    help: Help,
) -> Element<'a, Message> {
    match (card.is_open, &card.sheet) {
        (true, _) => open(card, typed, frames, document, chain, carry, help),
        (false, Some(shown)) => sheet(card, shown, document),
        (false, None) => tile(card, document, help),
    }
}

/// Returns the plate of `card`, which stands at the same place on its tile and laid open, and by
/// which it is tagged: under a veil where the node is switched off. The plate of the card on top
/// of a stack has the badge of the stack in the corner that has no dots.
fn plate<'a>(
    card: &'a Card,
    document: &'a Document,
    help: Help,
) -> Element<'a, Message> {
    // the newest figure held of a plot lies small on its plate, and its icon while it holds none
    let room = Size::new(PLATE.width - spacing::S, PLATE.height - spacing::S);
    let drawn = match &card.thumb {
        Some(thumb) => thumb.view(room, false),
        None => container(icon(&card.icon, ICON))
            .width(room.width)
            .height(room.height)
            .boxed(),
    };
    let plate = container(drawn)
        .center_x(PLATE.width)
        .center_y(PLATE.height)
        .style(theme::container::section);
    let veil = (!card.is_enabled).then(|| {
        container(space())
            .center(Fill)
            .style(theme::container::veil)
    });
    tagged(card, document, stack![plate, veil, badge(card, help)])
}

/// Returns `face`, by which `card` is tagged: in its corner a dot for each tag, and a right press
/// on it asks for the picker of them.
fn tagged<'a>(
    card: &'a Card,
    document: &'a Document,
    face: impl Widget<Message> + 'a,
) -> Element<'a, Message> {
    let own = Carrier::Node(card.spot.clone()).tags(document);
    let through: Vec<&str> = card
        .through
        .iter()
        .map(String::as_str)
        .filter(|tag| !own.contains(tag))
        .collect();
    let dots = container(tags::dots(&document.ui, &own, &through))
        .align_right(Fill)
        .align_bottom(Fill)
        .padding(spacing::XS);
    right_pressed(stack![face, dots], Message::Tag)
}

/// Returns one line of `written` that is cut short, as the name of a block and an id are.
pub(crate) fn line<'a>(written: impl IntoFragment<'a>) -> Text<'a> {
    text(written)
        .width(Fill)
        .wrapping(Wrapping::None)
}

/// Returns a line of an open card: `label` set in by `depth`, `control`, and `sign` or its room.
fn labelled<'a>(
    depth: usize,
    label: Element<'a, Message>,
    control: Element<'a, Message>,
    sign: Option<Element<'a, Message>>,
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
