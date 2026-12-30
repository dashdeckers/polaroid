//! The rail of a card: a socket for each hole of its node, with what the node gives it.

use iced::widget::{column, container, text};
use iced::{Element, Fill, Widget};
use polaroid_core::Pointer;
use polaroid_edit::{Onto, Place, Root};
use polaroid_iced::theme::{self, radius, size, spacing};

use super::chain::{code, cross};
use super::form::{form, handle, kind, said, target};
use super::{Looks, Message, labelled};
use crate::{Card, Socket};

/// What a card without a rail says while what is carried would become a hole on it.
pub const MAKES: &str = "Let go here to make it a hole of this card.";

/// Returns the rail of `card`: a line for each hole of its node or of the group it stands for, in
/// the order they first stand there, and for what it gives that no hole reads. With neither there
/// is none.
pub fn rail<'a>(
    card: &'a Card,
    looks: Looks<'a>,
) -> Option<Element<'a, Message>> {
    let socket = |socket: &'a Socket| {
        let place = Place {
            root: Root::Node(card.spot.clone()),
            at: Pointer::from("/with").join(&socket.hole),
        };
        let given = &socket.form.args;
        let is_expr = socket
            .form
            .part(0)
            .is_some_and(|whole| whole.field.is_expr);
        let label = code(format!("${}", socket.hole));
        let label = match socket.is_read {
            true => label,
            false => label.style(theme::text::error),
        };
        // what a socket is given is lifted out of it by the name of its hole, and no default is
        let label = match socket.is_given && !given.is_null() {
            false => label.boxed(),
            true => {
                let (takes, said) = (kind(is_expr), said(given, is_expr, looks));
                handle(label.boxed(), &place, takes, socket.hole.clone(), said).boxed()
            }
        };
        // a hole that is given nothing is left open
        let cross = socket
            .is_given
            .then(|| {
                looks
                    .help
                    .of(cross(place.clone(), None), "Takes out what is given here.")
            });
        let looks = looks.within(("/with", &socket.hole));
        labelled(0, label, form(&socket.form, &place, None, looks), cross)
    };
    let sockets: Vec<_> = card
        .rail
        .iter()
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
    let is_lit = looks
        .carry
        .takes(&onto, looks.document);
    is_lit.then(|| {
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
