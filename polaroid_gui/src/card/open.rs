//! A card laid open: its plate and controls where its tile has them, its head, and its lines.

use iced::widget::{column, container, opaque, row, scrollable, stack, text};
use iced::{Element, Fill, Shrink, Size, Theme, Widget};
use polaroid_core::FrameId;
use polaroid_edit::{Place, Root};
use polaroid_iced::theme::{self, line, size, spacing};
use polaroid_iced::{Help, hold};

use super::controls::controls;
use super::form::form;
use super::gallery::{self, gallery};
use super::head::head;
use super::ports::{inputs, outputs};
use super::rail::{makes, rail};
use super::table::table;
use super::{Looks, Message, Typing, block, chain, plate};
use crate::tags::Tags;
use crate::theme::tile::{GAP, PAD, PLATE};
use crate::{Card, carry};

/// How tall the lines of a card stay at the least over a gallery: three lines of text.
const LEAST: f32 = 3.0 * line(size::TEXT);

/// Returns the room that an open card as large as `bounds` leaves the figure of its gallery: as
/// wide as the card, and as tall as leaves its lines `LEAST`.
pub fn room(bounds: Size) -> Size {
    let under = bounds.height - 2.0 * PAD - PLATE.height - 2.0 * GAP;
    let tall = (under - gallery::UNDER - GAP - LEAST).max(0.0);
    Size::new(bounds.width - 2.0 * PAD, tall)
}

/// Returns `card` laid open: its head, what its block says, its ports, and what is wrong with it.
pub fn open<'a>(
    card: &'a Card,
    typed: Option<&'a Typing>,
    frames: &'a [FrameId],
    tags: Tags<'a>,
    chain: chain::Chains<'a>,
    carry: &'a carry::State,
    help: Help,
) -> Element<'a, Message> {
    let fine = |said: &'a Option<String>, style: fn(&Theme) -> text::Style| {
        let said = text(said.as_deref()?)
            .size(size::NOTE)
            .style(style);
        Some(said.boxed())
    };
    let top = row![
        plate(card, tags, help),
        controls(card, help),
        column![
            head(card, typed, help),
            block(card)
        ]
        .spacing(spacing::XXS)
    ]
    .spacing(GAP);
    let args = Place {
        root: Root::Node(card.spot.clone()),
        at: "/args".into(),
    };
    let looks = Looks {
        typed: typed.and_then(|typed| Some((typed.at.as_ref()?, typed.text.as_str()))),
        chain,
        carry,
        document: tags.document,
        // what a drop pushes out of a field comes to lie to the right of the card
        beside: Some((
            (card.bounds.x + card.bounds.width + spacing::L).round() as i64,
            card.bounds
                .y
                .round() as i64,
        )),
        wrong: card.fault.as_ref(),
        help,
    };
    let rail = rail(card, looks);
    // a card without a rail says over its lines what a carry would make, and moves none of them
    let makes = rail
        .is_none()
        .then(|| makes(card, looks))
        .flatten();
    let lines = [
        fine(&card.help, theme::text::muted),
        Some(inputs(card, frames).boxed()),
        outputs(card),
        rail,
        Some(form(
            &card.form,
            &args,
            card.wrong
                .as_deref(),
            looks,
        )),
        // what is wrong with an arg is said on its line of the form
        fine(&card.wrong, theme::text::error).filter(|_| {
            card.form
                .faulted
                .is_none()
        }),
    ];
    let lines = column(
        lines
            .into_iter()
            .flatten(),
    )
    .spacing(GAP);
    // a press on what lies under the head is the card's own, so the card is dragged by its head
    let lines = opaque(hold(scrollable(lines).spacing(spacing::XS)));
    let lines = stack![lines, makes];
    // the lines scroll in what the table's least leaves them, which is half at the least
    let under = card.bounds.height - 2.0 * PAD - PLATE.height - 2.0 * GAP;
    let room = room(card.bounds.size());
    let shown = card
        .gallery
        .as_ref()
        .map(|shown| gallery(shown, room, help).map(Message::Gallery));
    let (table, most) = match table(card) {
        Some((table, least)) => (Some(table), Shrink.max(under - least.min(under / 2.0))),
        None => (None, Fill),
    };
    let lines = container(lines).height(most);
    container(column![top, lines, shown, table].spacing(GAP))
        .padding(PAD)
        .width(Fill)
        .height(Fill)
        .style(theme::container::card)
        .boxed()
}
