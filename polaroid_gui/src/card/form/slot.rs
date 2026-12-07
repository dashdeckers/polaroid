//! A slot of a form: a place that takes what the cursor carries, and what lifts what it holds.

use iced::widget::{container, mouse_area, space, stack};
use iced::{Element, Fill, Widget, mouse};
use polaroid_core::names::{Kind, reference};
use polaroid_edit::{Carried, Onto, Place, Root, Slot, dropped};
use polaroid_iced::theme::{self, radius, spacing};
use serde_json::Value;

use super::Looks;
use crate::METHODS;
use crate::card::Message;
use crate::card::chain::code;
use crate::carry::{self, Lifted};

/// Returns what a place takes: an expression where its schema is one, else a value.
fn kind(is_expr: bool) -> Kind {
    match is_expr {
        true => Kind::Expression,
        false => Kind::Value,
    }
}

/// Says `held` as the cursor carries it: a name and an expression as code, a value as JSON.
pub fn said(
    held: &Value,
    is_expr: bool,
) -> String {
    match is_expr || reference(held).is_some() {
        true => polaroid_chain::text(&METHODS, held),
        false => held.to_string(),
    }
}

/// Returns `content` as the slot at `place`: outlined while what is carried may be let go on
/// it, and filled while it would take the drop. The whole of an entry is no slot.
pub fn slot<'a>(
    content: Element<'a, Message>,
    place: &Place,
    is_expr: bool,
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
        takes: kind(is_expr),
        beside: looks.beside,
    };
    let carry = looks.carry;
    let onto = Onto::Slot(slot.clone());
    let is_lit = carry
        .carried()
        .and_then(|carried| dropped(looks.document, &carry.around, carried, &onto, carry.is_copy))
        .is_some();
    let is_taking = carry.target() == Some(&slot);
    // the outline lies over what fills the slot, which is as large as it was
    let mark = container(space())
        .width(Fill)
        .height(Fill)
        .style(theme::container::slot(is_lit, is_taking));
    let area = mouse_area(stack![content, mark]);
    let over = |is_over| Message::Carry(carry::Message::Over(slot.clone(), is_over));
    match is_lit {
        true => area
            .on_enter(over(true))
            .on_exit(over(false))
            .boxed(),
        false => area.boxed(),
    }
}

/// Returns `content` as what lifts what the slot at `place` holds, which the cursor shows as
/// `text`.
pub fn handle<'a>(
    content: Element<'a, Message>,
    place: &Place,
    is_expr: bool,
    text: String,
) -> Element<'a, Message> {
    let lifted = Lifted {
        carried: Carried::Held(place.clone(), kind(is_expr)),
        text,
        is_chip: false,
    };
    mouse_area(content)
        .on_press(Message::Carry(carry::Message::Pressed(lifted)))
        .interaction(mouse::Interaction::Grab)
        .boxed()
}

/// Returns the name `text` that the slot at `place` holds, as a pill that is lifted out of it.
pub fn token<'a>(
    text: String,
    place: &Place,
    is_expr: bool,
) -> Element<'a, Message> {
    let pill = container(code(text.clone()))
        .padding([0.0, spacing::S])
        .style(theme::container::raised(radius::FULL));
    handle(pill.boxed(), place, is_expr, text)
}
