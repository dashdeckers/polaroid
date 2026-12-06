//! The form of an open card: a line for each field of its node's args.

mod control;

use std::collections::HashSet;

use iced::widget::{column, text};
use iced::{Element, Widget};
use polaroid_core::Pointer;
use polaroid_edit::{Edit, Place};
use polaroid_form::{Control, Field, Stands};
use polaroid_iced::theme::{self, size, spacing};
use polaroid_iced::{Help, Sign, signed};
use serde_json::Value;

use self::control::control;
use super::{Message, labelled};
use crate::Form;

/// Returns the lines of `form`, whose value lies at `place` in the file: one for each field.
pub fn form<'a>(
    form: &'a Form,
    place: &Place,
    typed: Option<(&'a Pointer, &'a str)>,
    wrong: Option<&'a str>,
    help: Help,
) -> impl Widget<Message> + use<'a> {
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
            let typed = typed
                .filter(|(at, _)| *at == &field.at)
                .map(|(_, text)| text);
            let wrong = wrong.filter(|_| form.faulted == Some(row));
            let above = field
                .at
                .as_str()
                .rsplit_once('/')
                .map_or("", |(above, _)| above);
            let at = format!("{}{}", place.at.as_str(), field.at.as_str());
            let place = Place {
                root: place.root.clone(),
                at: at.as_str().into(),
            };
            let is_item = lists.contains(above);
            let held = (&form.args, field);
            let line = line(held, place, is_item, typed, wrong.is_some(), help);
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
    column(lines.collect::<Vec<_>>()).spacing(spacing::XS)
}

/// Returns the line of a field of these args, whose value lies at `place`: its label, set in
/// as deep as it lies, its control, and its cross.
fn line<'a>(
    (args, field): (&'a Value, &'a Field),
    place: Place,
    is_item: bool,
    typed: Option<&'a str>,
    is_wrong: bool,
    help: Help,
) -> Element<'a, Message> {
    let depth = field
        .at
        .keys()
        .count()
        .saturating_sub(1);
    let label = text(&field.label).size(size::NOTE);
    let label = help.of(
        label,
        field
            .help
            .as_deref(),
    );
    // an item of a list is taken out; what may be null and is not is made null
    let cleared = match (is_item, field.may_be_null && field.stands != Stands::Null) {
        (true, _) => Some(None),
        (false, true) => Some(Some(Value::Null)),
        (false, false) => None,
    };
    let cross = cleared.map(|value| {
        signed(Sign::Cross, false).on_press(Message::Edit(Edit::Put(place.clone(), value)))
    });
    labelled(
        depth,
        label,
        control(args, field, place, typed, is_wrong),
        cross,
    )
}
