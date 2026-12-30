//! A card laid open: its plate and controls where its tile has them, its head, and its lines.

use iced::widget::{column, container, opaque, row, scrollable, stack, text};
use iced::{Element, Fill, Point, Rectangle, Shrink, Size, Theme, Widget, padding};
use polaroid_core::{Document, FrameId};
use polaroid_edit::{Place, Root};
use polaroid_iced::Help;
use polaroid_iced::theme::{self, line, size, spacing};

use super::controls::controls;
use super::form::form;
use super::gallery::{self, gallery};
use super::head::head;
use super::ports::{inputs, outputs};
use super::rail::{makes, rail};
use super::table::table;
use super::{Looks, Message, Typing, block, chain, plate};
use crate::shown::{aside, said};
use crate::theme::tile::{GAP, PAD, PLATE};
use crate::{Card, carry};

/// How tall the lines of a card stay at the least over a gallery: three lines of text.
const LEAST: f32 = 3.0 * line(size::TEXT);

/// How tall an open card is but for what lies under its head: the head, and the room about it.
const HEAD: f32 = 2.0 * PAD + PLATE.height + 2.0 * GAP;

/// How much taller than the figure of its gallery an open card is.
pub const BESIDE: f32 = HEAD + LEAST + GAP + gallery::UNDER;

/// Returns the room that an open card as large as `bounds` leaves the figure of its gallery: as
/// wide as the card, and as tall as leaves its lines `LEAST`.
pub fn room(bounds: Size) -> Size {
    Size::new(bounds.width - 2.0 * PAD, (bounds.height - BESIDE).max(0.0))
}

/// Returns `card` laid open: its head, what its block says, its ports, and what is wrong with it.
pub fn open<'a>(
    card: &'a Card,
    typed: Option<&'a Typing>,
    frames: &'a [FrameId],
    document: &'a Document,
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
        plate(card, document, help),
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
    // what a drop pushes out of a field lies right of the card, a step on where a chip lies
    let Rectangle { x, y, width, .. } = card.bounds;
    let beside = Point::new(x + width + spacing::L, y);
    let chips = document.ui["chips"].as_object();
    let chips: Vec<Point> = chips
        .into_iter()
        .flatten()
        .filter_map(|(_, at)| said(at))
        .collect();
    let beside = beside + aside(&[beside], &chips);
    let looks = Looks {
        typed: typed.and_then(|typed| Some((typed.at.as_ref()?, typed.text.as_str()))),
        chain,
        carry,
        document,
        beside: Some((beside.x.round() as i64, beside.y.round() as i64)),
        wrong: card.fault.as_ref(),
        help,
        // what a card gives its group may name a column that is made in there
        inputs: match card.opens {
            Some(_) => &[],
            None => &card.inputs,
        },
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
    .spacing(GAP)
    // the room of the scroll bar, whether it shows or not
    .padding(padding::right(spacing::L));
    // a press and a wheel on the lines are theirs, so the card is dragged by its head
    let lines = opaque(scrollable(lines)).capture_scroll(true);
    let lines = stack![lines, makes];
    // the table has the room of all its rows, up to half, and the lines scroll in the rest
    let under = card.bounds.height - HEAD;
    let room = room(card.bounds.size());
    let shown = card
        .gallery
        .as_ref()
        .map(|shown| gallery(shown, card.thumb.as_ref(), room, help).map(Message::Gallery));
    let (table, most) = match table(card) {
        Some((table, tall)) => (Some(table), Shrink.max(under - tall.min(under / 2.0))),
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
