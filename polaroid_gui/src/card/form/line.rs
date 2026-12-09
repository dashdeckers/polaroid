//! A line of a form: the label of its field, what folds it, its control, and its cross.

use iced::widget::text::{Ellipsis, Wrapping};
use iced::widget::{button, column, row, text};
use iced::{Center, Element, Widget};
use polaroid_edit::{Edit, Place};
use polaroid_form::{Control, Stands};
use polaroid_iced::theme::{self, control as side, size, spacing};
use polaroid_iced::{Sign, signed};
use serde_json::Value;

use super::{Looks, control, slot};
use crate::card::{Message, labelled};
use crate::{Fold, Form, Turn};

/// Returns the line of the field of `row` of `form`, whose value lies at `place`: its label,
/// set in as deep as it lies, its control, and its cross. A chain lies under its label, as wide
/// as the form.
pub(super) fn line<'a>(
    (form, row): (&'a Form, usize),
    place: Place,
    (is_item, is_wrong): (bool, bool),
    fold: Fold,
    looks: Looks<'a>,
) -> Option<Element<'a, Message>> {
    let field = form
        .fields
        .get(row)?;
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
    let turn = |turn, is_on| Message::Fold(field.at.clone(), turn, is_on);
    // the arrows of a card: one to the left opens what one down closes
    let label = match fold.is_folded {
        Some(is_folded) => {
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
    let control = match (fold.is_folded, fold.rest, is_slot) {
        (_, _, true) => {
            let control = control(form, field, place.clone(), looks, is_wrong);
            slot(control, &place, takes, looks)
        }
        // a folded line says what is set under it, and an object offers what is left out of it
        (Some(true), ..) => text(form.says(row))
            .size(size::NOTE)
            .style(theme::text::muted)
            .wrapping(Wrapping::None)
            .ellipsis(Ellipsis::End)
            .boxed(),
        (_, Some((left, is_whole)), _) => {
            let says = match is_whole {
                true => "less".to_owned(),
                false => format!("{left} more"),
            };
            button(text(says).size(size::NOTE))
                .height(side::S)
                .padding([spacing::XXS, spacing::S])
                .style(theme::button::tonal)
                .on_press(turn(Turn::Whole, !is_whole))
                .boxed()
        }
        _ => control(form, field, place.clone(), looks, is_wrong),
    };
    // an expression that is the whole of what is drawn has no line of its own above its chain
    let is_alone = field
        .label
        .is_empty()
        && cross.is_none();
    Some(match (is_chain, is_alone) {
        (true, true) => control,
        (true, false) => column![
            labelled(depth, label, text("").boxed(), cross),
            control
        ]
        .spacing(spacing::XXS)
        .boxed(),
        (false, _) => labelled(depth, label, control, cross),
    })
}
