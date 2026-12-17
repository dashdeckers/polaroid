//! The rail of a card: a socket for each hole of its node, with what the node gives it.

use iced::widget::{column, container, text};
use iced::{Element, Fill, Widget};
use polaroid_core::Pointer;
use polaroid_core::names::Kind;
use polaroid_edit::{Edit, Onto, Place, Root, holes};
use polaroid_iced::theme::{self, radius, size, spacing};
use polaroid_iced::{Sign, signed};
use serde_json::Value;

use super::chain::code;
use super::form::{filler, handle, is_lit, said, slot, target};
use super::{Looks, Message, labelled};
use crate::Card;

/// What a card without a rail says while what is carried would become a hole on it.
pub const MAKES: &str = "Let go here to make it a hole of this card.";

/// Returns the rail of `card`: a line for each hole of its node, in the order they first
/// stand in its args, and for what it gives that no hole reads. With neither there is none.
pub fn rail<'a>(
    card: &'a Card,
    looks: Looks<'a>,
) -> Option<Element<'a, Message>> {
    let around = &looks.carry.around;
    let node = card
        .spot
        .node(looks.document, around)?;
    let holes = holes(looks.document, around, &card.spot);
    let stray = node
        .with
        .keys()
        .filter(|given| !holes.contains(given));
    let socket = |(hole, is_read): (&String, bool)| {
        let place = Place {
            root: Root::Node(card.spot.clone()),
            at: Pointer::from("/with").join(hole),
        };
        let given = node
            .with
            .get(hole)
            .unwrap_or(&Value::Null);
        let label = match is_read {
            true => code(format!("${hole}")),
            false => code(format!("${hole}")).style(theme::text::error),
        };
        // what a socket holds is lifted out of it by the name of its hole
        let label = match given.is_null() {
            true => label.boxed(),
            false => handle(label.boxed(), &place, Kind::Hole, said(given, true, looks)).boxed(),
        };
        // what no hole reads is only there to be taken out
        let cross = (!is_read).then(|| {
            signed(Sign::Cross, false).on_press(Message::Edit(Edit::Put(place.clone(), None)))
        });
        let filled = slot(filler(given, &place, looks), &place, Kind::Hole, looks);
        labelled(0, label, filled, cross)
    };
    let read = holes
        .iter()
        .map(|hole| (hole, true));
    let sockets: Vec<_> = read
        .chain(stray.map(|given| (given, false)))
        .map(socket)
        .collect();
    let onto = Onto::Rail(card.spot.clone());
    (!sockets.is_empty()).then(|| {
        let rail = column(sockets).spacing(spacing::XS);
        target(rail.boxed(), onto, looks)
    })
}

/// Returns what takes a drop in place of the rail of `card` where it has none, while what is
/// carried would become a hole on it: a line that says so, raised to lie over the card's lines.
pub fn makes<'a>(
    card: &'a Card,
    looks: Looks<'a>,
) -> Option<Element<'a, Message>> {
    let onto = Onto::Rail(card.spot.clone());
    is_lit(&onto, looks).then(|| {
        let said = text(MAKES)
            .size(size::NOTE)
            .style(theme::text::muted);
        let line = container(said)
            .padding([spacing::XXS, spacing::S])
            .width(Fill)
            .style(theme::container::raised(radius::S));
        target(line.boxed(), onto, looks)
    })
}
