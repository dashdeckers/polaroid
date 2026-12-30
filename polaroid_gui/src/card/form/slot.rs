//! A slot of a form: a place that takes what the cursor carries, and what lifts what it holds.

use iced::widget::{container, mouse_area, space, stack};
use iced::{Element, Fill, Widget};
use polaroid_core::names::{Kind, Reference, reference};
use polaroid_edit::{Carried, Onto, Place, Slot};
use polaroid_form::Control;
use polaroid_iced::apart;
use polaroid_iced::theme::{self, radius, spacing};
use serde_json::Value;

use super::Looks;
use crate::card::Message;
use crate::card::chain::code;
use crate::carry::{self, Lifted};

/// Checks whether a place of `control` is a slot: one value, and not a holder of several.
pub fn is_slot(control: &Control) -> bool {
    !matches!(
        control,
        Control::Object | Control::Tuple | Control::Map(_) | Control::List(_)
    )
}

/// Returns what a field takes: an expression where its schema is one, else a value.
pub fn kind(is_expr: bool) -> Kind {
    match is_expr {
        true => Kind::Expression,
        false => Kind::Value,
    }
}

/// Says `held` as the cursor carries it: a name and an expression as code, a value as JSON.
pub fn said(
    held: &Value,
    is_expr: bool,
    looks: Looks<'_>,
) -> String {
    match is_expr || reference(held).is_some() {
        true => polaroid_chain::text(looks.chain.methods, held),
        false => held.to_string(),
    }
}

/// Returns `content` as the target of a drop `onto` it: outlined while what is carried may be
/// let go there, and veiled while it would take the drop. The slot that what is carried was lifted
/// out of hears of the drop too, and shows nothing. The slot at the place a check found its node
/// wrong at is outlined as refused.
pub fn target<'a>(
    content: Element<'a, Message>,
    onto: Onto,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let is_lit = looks
        .carry
        .takes(&onto, looks.document);
    let is_taking = looks.carry.target() == Some(&onto);
    let is_wrong = matches!(&onto, Onto::Slot(slot) if looks.wrong == Some(&slot.place));
    // the outline lies over what fills it, which is as large as it was
    let mark = container(space())
        .width(Fill)
        .height(Fill)
        .style(theme::container::slot(is_lit, is_taking, is_wrong));
    let area = mouse_area(apart(stack![content, mark]));
    // the slot it was lifted out of hears of it too, so that nothing around that slot takes it
    let is_from = matches!(&onto, Onto::Slot(slot) if looks.carry.is_from(&slot.place));
    let over = Message::Carry(carry::Message::Over(onto.clone()));
    match is_lit || is_from {
        true => area
            .on_move(move |_| over.clone())
            .on_release(Message::Carry(carry::Message::Dropped(onto)))
            .boxed(),
        false => area.boxed(),
    }
}

/// Returns `content` as the slot at `place` that takes `takes`.
pub fn slot<'a>(
    content: Element<'a, Message>,
    place: &Place,
    takes: Kind,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let slot = Slot {
        place: place.clone(),
        takes,
        beside: looks.beside,
    };
    target(content, Onto::Slot(slot), looks)
}

/// Returns `content` as what lifts what the slot at `place`, `called` so, holds, which the
/// cursor shows as `text`.
pub fn handle<'a>(
    content: Element<'a, Message>,
    place: &Place,
    kind: Kind,
    called: String,
    text: String,
) -> Element<'a, Message> {
    polaroid_iced::handle(content, lifts(place, kind, called, text), None)
}

/// Returns the name `named` that the slot at `place` holds, as a pill that is lifted out of it
/// and tells `opens` at a second press in a row.
pub fn token<'a>(
    named: &Reference,
    place: &Place,
    kind: Kind,
    opens: Message,
) -> Element<'a, Message> {
    let (called, text) = (
        named
            .name
            .to_owned(),
        named.to_string(),
    );
    let pill = container(code(text.clone()))
        .padding([0.0, spacing::S])
        .style(theme::container::raised(radius::FULL));
    polaroid_iced::handle(pill, lifts(place, kind, called, text), opens)
}

/// Returns what a press tells of what the slot at `place`, `called` so, holds, which the cursor
/// shows as `text`: that it may be lifted.
fn lifts(
    place: &Place,
    kind: Kind,
    called: String,
    text: String,
) -> Message {
    let lifted = Lifted {
        carried: Carried::Held(place.clone(), kind, called),
        text,
        lies: None,
    };
    Message::Carry(carry::Message::Pressed(lifted))
}
