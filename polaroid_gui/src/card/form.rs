//! The form of an open card: a line for each field of its node's args.

mod control;
mod filler;
mod slot;

use std::collections::HashSet;

use iced::widget::{column, text};
use iced::{Element, Widget};
use polaroid_core::{Document, Pointer};
use polaroid_edit::{Edit, Place};
use polaroid_form::{Control, Field, Stands};
use polaroid_iced::theme::{self, size, spacing};
use polaroid_iced::{Help, Sign, signed};
use serde_json::Value;

pub use self::control::control;
pub use self::filler::{filler, named, tag, typed};
pub use self::slot::{handle, is_lit, kind, said, slot, target, token};
use super::{Message, chain, labelled};
use crate::{Form, carry};

/// What a form is drawn with beside what it holds: what is typed into the field at a pointer
/// and no file holds, how a person chose its chains to be drawn, what the cursor carries over
/// the file, where beside it a chip has room to lie, and whether help shows.
#[derive(Clone, Copy)]
pub struct Looks<'a> {
    pub typed: Option<(&'a Pointer, &'a str)>,
    pub chain: chain::Chains<'a>,
    pub carry: &'a carry::State,
    pub document: &'a Document,
    pub beside: Option<(i64, i64)>,
    pub help: Help,
}

/// Returns the place that lies `at` under `place`.
pub fn under(
    place: &Place,
    at: &str,
) -> Place {
    Place {
        root: place.root.clone(),
        at: format!("{}{at}", place.at.as_str())
            .as_str()
            .into(),
    }
}

/// Returns the lines of `form`, whose value lies at `place` in the file: one for each field,
/// and what is `wrong` with it under the line it is about.
pub fn form<'a>(
    form: &'a Form,
    place: &Place,
    wrong: Option<&'a str>,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let lists: HashSet<&str> = form
        .fields
        .iter()
        .filter(|field| matches!(field.control.held(), Control::List(_)))
        .map(|field| field.at.as_str())
        .collect();
    let is_bare = form
        .fields
        .first()
        .is_some_and(|whole| matches!(whole.control.held(), Control::Object | Control::Tuple));
    let lines = form
        .fields
        .iter()
        .enumerate()
        // the value as a whole has a line where something is drawn for it
        .skip(usize::from(is_bare))
        .map(|(row, field)| {
            let wrong = wrong.filter(|_| form.faulted == Some(row));
            let above = field
                .at
                .as_str()
                .rsplit_once('/')
                .map_or("", |(above, _)| above);
            let place = under(place, field.at.as_str());
            let is_item = lists.contains(above);
            let line = line((form, field), place, is_item, wrong.is_some(), looks);
            match wrong {
                Some(wrong) => column![
                    line,
                    text(wrong)
                        .size(size::NOTE)
                        .style(theme::text::error)
                ]
                .spacing(spacing::XXS)
                .boxed(),
                None => line,
            }
        });
    column(lines.collect::<Vec<_>>())
        .spacing(spacing::XS)
        .boxed()
}

/// Returns the line of a field of `form`, whose value lies at `place`: its label, set in as
/// deep as it lies, its control, and its cross. A chain lies under its label, as wide as the form.
fn line<'a>(
    (form, field): (&'a Form, &'a Field),
    place: Place,
    is_item: bool,
    is_wrong: bool,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let depth = field
        .at
        .keys()
        .count()
        .saturating_sub(1);
    let label = text(&field.label).size(size::NOTE);
    let label = looks.help.of(
        label,
        field
            .help
            .as_deref(),
    );
    let held = form
        .args
        .pointer(field.at.as_str())
        .filter(|held| {
            !held.is_null()
                && !field
                    .label
                    .is_empty()
        });
    let is_slot = !matches!(
        field.control.held(),
        Control::Object
            | Control::Tuple
            | Control::Map(_)
            | Control::Keyed(_)
            | Control::List(_)
            | Control::Grid(_)
    );
    // what a slot holds is lifted out of it by its label
    let takes = slot::kind(field.is_expr);
    let label = match held.filter(|_| is_slot) {
        Some(held) => slot::handle(label, &place, takes, slot::said(held, field.is_expr, looks)),
        None => label,
    };
    let is_chain = form
        .chains
        .contains_key(&field.at);
    // an item of a list and a name are taken out; what may be null and is not is made null. The
    // call of a kernel is a chain, whose line has a cross of its own
    let is_name = field.control.held() == &Control::Name && !is_chain;
    let cleared = match (is_item, field.may_be_null && field.stands != Stands::Null) {
        (true, _) => Some(None),
        (false, true) => Some(Some(Value::Null)),
        (false, false) if is_name => Some(None),
        (false, false) => None,
    };
    let cross = cleared.map(|value| {
        signed(Sign::Cross, false).on_press(Message::Edit(Edit::Put(place.clone(), value)))
    });
    let control = control(form, field, place.clone(), looks, is_wrong);
    let control = match is_slot {
        true => slot(control, &place, takes, looks),
        false => control,
    };
    // an expression that is the whole of what is drawn has no line of its own above its chain
    match (
        is_chain,
        field
            .label
            .is_empty()
            && cross.is_none(),
    ) {
        (true, true) => control,
        (true, false) => column![
            labelled(depth, label, text("").boxed(), cross),
            control
        ]
        .spacing(spacing::XXS)
        .boxed(),
        (false, _) => labelled(depth, label, control, cross),
    }
}
