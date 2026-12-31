//! A line of a form: the label of its field, what folds it, its control, and its cross.

use iced::widget::text::{Ellipsis, Wrapping};
use iced::widget::{button, column, container, row, space, text};
use iced::{Center, Element, Fill, Shrink, Widget, padding};
use polaroid_edit::Place;
use polaroid_form::Control;
use polaroid_iced::theme::{self, control as side, size, spacing};
use polaroid_iced::{Sign, signed};
use serde_json::Value;

use super::key::key;
use super::{Dress, Looks, control, kinds, shown, slot, under};
use crate::card::chain::cross;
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

/// Returns the line of `form` that is `listed`, where the form lies at `root`: the label of its
/// field, set in as deep as it lies, its control, and its cross; or the word of its group. The
/// label of an entry of a map is the field of its key. A chain lies under its label, set in
/// as deep.
pub(super) fn line<'a>(
    (form, listed): (&'a Form, &'a Listed),
    root: &Place,
    is_wrong: bool,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let Some(part) = form.part(listed.row) else {
        return space().boxed();
    };
    let field = part.field;
    let place = under(root, field.at.as_str());
    // a field that says which input it reads is offered the columns of that one alone
    let named = &field.look.reads;
    let read = looks
        .inputs
        .chunks(1)
        .find(|input| named.as_ref() == Some(&input[0].name));
    let looks = Looks {
        inputs: read.unwrap_or(looks.inputs),
        ..looks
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
    let is_item = form.is_item(field);
    // the whole form is no entry, though it lies under itself
    let entries = form
        .above(field)
        .filter(|above| above.at != field.at && matches!(above.control.held(), Control::Map(_)))
        .and_then(|above| {
            let (entries, _) = shown(form, above);
            Some((above, entries.as_object()?))
        });
    let is_entry = entries.is_some();
    let held = form
        .args
        .pointer(field.at.as_str())
        .filter(|held| {
            !held.is_null()
                && (is_entry
                    || !field
                        .label
                        .is_empty())
        });
    let is_slot = slot::is_slot(field.control.held());
    // what a slot holds is lifted out of it by its label, which for an item or an entry is a grip
    let takes = slot::kind(field.is_expr);
    let (label, says) = match (is_item || is_entry, is_slot) {
        (true, true) => (signed(Sign::Grip, false).boxed(), None),
        (true, false) if is_entry => (space().boxed(), None),
        _ => (label.boxed(), field.help.as_ref()),
    };
    let label = match held.filter(|_| is_slot) {
        Some(held) => {
            let said = slot::said(held, field.is_expr, looks);
            slot::handle(label, &place, takes, part.called(), said)
        }
        None => label,
    };
    let label = looks
        .help
        .beside(label, says.map(String::as_str));
    let label = match entries {
        Some((above, entries)) => {
            let name = field
                .at
                .keys()
                .last()
                .unwrap_or_default();
            // the keys of a map are names of columns only where its schema says so
            let offered = match named {
                Some(_) => looks.columns(),
                None => &[],
            };
            let map = under(root, above.at.as_str());
            let key = key(name, entries, map, offered, looks);
            row![label, key]
                .spacing(spacing::XXS)
                .align_y(Center)
                .boxed()
        }
        None => label,
    };
    let label = arrowed(label, fold.is_folded, &turn);
    let is_chain = form
        .chains
        .contains_key(&field.at);
    // the call of a kernel is a chain, whose line has a cross of its own
    let is_name = field.control.held() == &Control::Name && !is_chain;
    let (shown, _) = shown(form, field);
    let cleared = match (is_item || is_entry, field.may_be_null && !shown.is_null()) {
        (true, _) => Some(None),
        (false, true) => Some(Some(Value::Null)),
        (false, false) if is_name => Some(None),
        (false, false) => None,
    };
    // the whole of a form is taken out where it is held: at the head of its entry, or on the rail
    let cross = cleared
        .filter(|_| listed.row > 0)
        .map(|value| {
            let says = match &value {
                Some(_) => "Writes null here, in place of what stands.",
                None => "Takes this out.",
            };
            looks
                .help
                .of(cross(place.clone(), value), says)
        });
    let control = match rest(listed, &turn).filter(|_| !is_slot) {
        Some(rest) => rest,
        None => control(form, field, place.clone(), looks, Dress::Well, is_wrong),
    };
    let kinds = kinds(form, field, place.clone(), Dress::Well);
    // what fills its line fits beside no pick, so a chain that has one is as wide as it is drawn
    let wraps = is_chain && kinds.is_some();
    let kinded = |control| match kinds {
        // a chain has the pick at its first line, or over it where the two do not fit side by side
        Some(kinds) if wraps => row![kinds, control]
            .spacing(spacing::XXS)
            .width(Fill)
            .wrap()
            .boxed(),
        Some(kinds) => row![kinds, control]
            .spacing(spacing::XXS)
            .align_y(Center)
            .boxed(),
        None => control,
    };
    if is_item && is_slot {
        // what is let go on the grip of an item is let go on the item
        let item = row![
            label,
            container(control).width(match wraps {
                true => Shrink,
                false => Fill,
            })
        ]
        .spacing(spacing::XXS);
        return row![
            kinded(slot(item.boxed(), &place, takes, looks)),
            kept(cross)
        ]
        .padding(padding::left(depth as f32 * spacing::M))
        .spacing(spacing::XXS)
        .boxed();
    }
    let control = kinded(match is_slot {
        true => slot(control, &place, takes, looks),
        false => control,
    });
    let is_alone = field
        .label
        .is_empty()
        && cross.is_none();
    match (is_chain, is_alone) {
        (true, true) => control,
        (true, false) => column![
            labelled(depth, label, text("").boxed(), cross),
            container(control).padding(padding::left(depth as f32 * spacing::M))
        ]
        .spacing(spacing::XXS)
        .boxed(),
        (false, _) => labelled(depth, label, control, cross),
    }
}
