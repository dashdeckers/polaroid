//! A slot of a form: a place that takes what the cursor carries, and what lifts what it holds.

use iced::widget::{MouseArea, container, mouse_area, space, stack};
use iced::{Element, Fill, Widget, mouse};
use polaroid_core::names::{Kind, reference};
use polaroid_edit::{Carried, Onto, Place, Root, Slot, dropped};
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
        Control::Object
            | Control::Tuple
            | Control::Map(_)
            | Control::Keyed(_)
            | Control::List(_)
            | Control::Grid(_)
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

/// Checks whether what is carried may be let go `onto`.
pub fn is_lit(
    onto: &Onto,
    looks: Looks<'_>,
) -> bool {
    let carry = looks.carry;
    carry
        .carried()
        .and_then(|carried| dropped(looks.document, &carry.around, carried, onto, carry.is_copy))
        .is_some()
}

/// Returns `content` as the target of a drop `onto` it: outlined while what is carried may be
/// let go there, and veiled while it would take the drop. The slot at the place a check found
/// its node wrong at is outlined as refused.
pub fn target<'a>(
    content: Element<'a, Message>,
    onto: Onto,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let is_lit = is_lit(&onto, looks);
    let is_taking = looks.carry.target() == Some(&onto);
    let is_wrong = matches!(&onto, Onto::Slot(slot) if looks.wrong == Some(&slot.place));
    // the outline lies over what fills it, which is as large as it was
    let mark = container(space())
        .width(Fill)
        .height(Fill)
        .style(theme::container::slot(is_lit, is_taking, is_wrong));
    let area = mouse_area(apart(stack![content, mark]));
    let over = |is_over| Message::Carry(carry::Message::Over(onto.clone(), is_over));
    match is_lit {
        true => area
            .on_enter(over(true))
            .on_exit(over(false))
            .boxed(),
        false => area.boxed(),
    }
}

/// Returns `content` as the slot at `place` that takes `takes`. The whole of an entry is no slot.
pub fn slot<'a>(
    content: Element<'a, Message>,
    place: &Place,
    takes: Kind,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let is_entry = place.root == Root::File
        && place
            .at
            .keys()
            .count()
            < 3;
    if is_entry {
        return content;
    }
    let slot = Slot {
        place: place.clone(),
        takes,
        beside: looks.beside,
    };
    target(content, Onto::Slot(slot), looks)
}

/// Returns `content` as what lifts what the slot at `place` holds, which the cursor shows as
/// `text`.
pub fn handle<'a>(
    content: Element<'a, Message>,
    place: &Place,
    kind: Kind,
    text: String,
) -> MouseArea<'a, Message> {
    let lifted = Lifted {
        carried: Carried::Held(place.clone(), kind),
        text,
        is_chip: false,
    };
    mouse_area(content)
        .on_press(Message::Carry(carry::Message::Pressed(lifted)))
        .interaction(mouse::Interaction::Grab)
}

/// Returns the name `text` that the slot at `place` holds, as a pill that is lifted out of it.
pub fn token<'a>(
    text: String,
    place: &Place,
    kind: Kind,
) -> MouseArea<'a, Message> {
    let pill = container(code(text.clone()))
        .padding([0.0, spacing::S])
        .style(theme::container::raised(radius::FULL));
    handle(pill.boxed(), place, kind, text)
}
