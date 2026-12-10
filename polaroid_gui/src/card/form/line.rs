//! A line of a form: the label of its field, what folds it, its control, and its cross.

use iced::widget::text::{Ellipsis, Wrapping};
use iced::widget::{button, column, container, row, space, text};
use iced::{Center, Element, Fill, Widget, padding};
use polaroid_edit::{Edit, Place};
use polaroid_form::{Control, Stands};
use polaroid_iced::theme::{self, control as side, size, spacing};
use polaroid_iced::{Sign, signed};
use serde_json::Value;

use super::{Looks, control, slot};
use crate::card::controls::kept;
use crate::card::{Message, labelled};
use crate::{Form, Listed, Of, Turn};

/// Returns `label` with the arrow that folds the lines under it, where it has any: the arrows
/// of a card, of which the one to the left opens what the one down closes.
fn arrowed<'a>(
    label: Element<'a, Message>,
    is_folded: Option<bool>,
    turn: &impl Fn(Turn, bool) -> Message,
) -> Element<'a, Message> {
    let Some(is_folded) = is_folded else {
        return label;
    };
    let sign = match is_folded {
        true => Sign::Left,
        false => Sign::Down,
    };
    let arrow = signed(sign, false).on_press(turn(Turn::Folded, !is_folded));
    row![label, arrow]
        .spacing(spacing::XXS)
        .align_y(Center)
        .boxed()
}

/// Returns what a line that is `listed` shows of its fold where its control would stand:
/// what is set under it while it is folded, or the button of the fields left out of it.
fn rest<'a>(
    listed: &'a Listed,
    turn: &impl Fn(Turn, bool) -> Message,
) -> Option<Element<'a, Message>> {
    let quiet = |says: &'a str| {
        text(says)
            .size(size::NOTE)
            .style(theme::text::muted)
            .wrapping(Wrapping::None)
            .ellipsis(Ellipsis::End)
    };
    match (
        listed
            .fold
            .is_folded,
        listed.fold.rest,
    ) {
        (Some(true), _) => Some(quiet(&listed.says).boxed()),
        (_, Some((left, is_whole))) => {
            let says = match is_whole {
                true => "less".to_owned(),
                false => format!("{left} more"),
            };
            let rest = button(text(says).size(size::NOTE))
                .height(side::S)
                .padding([spacing::XXS, spacing::S])
                .style(theme::button::tonal)
                .on_press(turn(Turn::Whole, !is_whole));
            Some(rest.boxed())
        }
        _ => None,
    }
}

/// Returns the line of `form` that is `listed`, whose value lies at `place`: the label of its
/// field, set in as deep as it lies, its control, and its cross; or the word of its group. A
/// chain lies under its label, as wide as the form.
pub(super) fn line<'a>(
    (form, listed): (&'a Form, &'a Listed),
    place: Place,
    (is_item, is_wrong): (bool, bool),
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let Some(field) = form
        .fields
        .get(listed.row)
    else {
        return space().boxed();
    };
    let (depth, fold) = (listed.depth, listed.fold);
    let group = field
        .look
        .group
        .as_deref()
        .filter(|_| listed.is_head);
    let turn = |turn, is_on| {
        let of = match listed.is_head {
            true => Of::Group(field.at.clone()),
            false => Of::Field(field.at.clone()),
        };
        Message::Fold(of, turn, is_on)
    };
    if let Some(group) = group {
        let label = arrowed(
            text(group)
                .size(size::NOTE)
                .boxed(),
            fold.is_folded,
            &turn,
        );
        let rest = rest(listed, &turn).unwrap_or_else(|| space().boxed());
        return labelled(depth, label, rest, None);
    }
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
    // what a slot holds is lifted out of it by its label, which for an item of a list is a grip
    let takes = slot::kind(field.is_expr);
    let label = match is_item && is_slot {
        true => signed(Sign::Grip, false).boxed(),
        false => label,
    };
    let label = match held.filter(|_| is_slot) {
        Some(held) => slot::handle(label, &place, takes, slot::said(held, field.is_expr, looks)),
        None => label,
    };
    let label = arrowed(label, fold.is_folded, &turn);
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
    let control = match (is_slot, rest(listed, &turn)) {
        (false, Some(rest)) => rest,
        (true, _) => {
            let control = control(form, field, place.clone(), looks, is_wrong);
            slot(control, &place, takes, looks)
        }
        (false, None) => control(form, field, place.clone(), looks, is_wrong),
    };
    // an expression that is the whole of what is drawn has no line of its own above its chain
    let is_alone = field
        .label
        .is_empty()
        && cross.is_none();
    match (is_chain, is_alone) {
        _ if is_item && is_slot => row![
            label,
            container(control).width(Fill),
            kept(cross)
        ]
        .padding(padding::left(depth as f32 * spacing::M))
        .spacing(spacing::XXS)
        .boxed(),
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
