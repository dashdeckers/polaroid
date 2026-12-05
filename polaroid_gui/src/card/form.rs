//! The form of an open card: a line for each field of its node's args.

mod control;

use std::collections::HashSet;

use iced::widget::{column, text};
use iced::{Element, Widget};
use polaroid_form::{Control, Field, Stands};
use polaroid_iced::theme::{self, size, spacing};
use polaroid_iced::{Help, Sign, signed};
use serde_json::Value;

use self::control::control;
use super::{Message, Typing, labelled};
use crate::Card;

/// Returns the form of `card`: a line for each field under its args, with what is `typed` in one.
pub fn form<'a>(
    card: &'a Card,
    typed: Option<&'a Typing>,
    help: Help,
) -> impl Widget<Message> + 'a {
    let form = &card.form;
    let lists: HashSet<&str> = form
        .fields
        .iter()
        .filter(|field| matches!(field.control.held(), Control::List(_)))
        .map(|field| field.at.as_str())
        .collect();
    let lines = form
        .fields
        .iter()
        .enumerate()
        .skip(1)
        .map(move |(row, field)| {
            let typed = typed
                .filter(|typed| typed.at.as_ref() == Some(&field.at))
                .map(|typed| typed.text.as_str());
            let wrong = card
                .wrong
                .as_deref()
                .filter(|_| form.faulted == Some(row));
            let above = field
                .at
                .as_str()
                .rsplit_once('/')
                .map_or("", |(above, _)| above);
            let is_item = lists.contains(above);
            let line = line(card, field, is_item, typed, wrong.is_some(), help);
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
    column(lines).spacing(spacing::XS)
}

/// Returns the line of `field`: its label, set in as deep as it lies, its control, and its cross.
fn line<'a>(
    card: &'a Card,
    field: &'a Field,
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
    let place = format!("/args{}", field.at.as_str());
    let cross = cleared
        .map(|value| signed(Sign::Cross, false).on_press(Message::Edit(card.put(&place, value))));
    labelled(
        depth,
        label,
        control(card, field, place, typed, is_wrong),
        cross,
    )
}
