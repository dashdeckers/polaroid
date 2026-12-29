//! The head of an open card: its id in a field, the switch where it can be off, and its cross.

use iced::widget::{row, toggler};
use iced::{Center, Fill, Widget};
use polaroid_edit::Edit;
use polaroid_iced::theme::field::Tone;
use polaroid_iced::{Help, Sign, field, leave, signed};
use serde_json::json;

use super::{Message, Typing};
use crate::Card;
use crate::theme::tile::GAP;

/// Returns the head of `card`: what is `typed` for its id in a field, outlined while another id.
pub fn head<'a>(
    card: &'a Card,
    typed: Option<&'a Typing>,
    help: Help,
) -> impl Widget<Message> + 'a {
    let id = card.id.as_str();
    let typed = typed
        .filter(|typed| typed.at.is_none())
        .map_or(id, |typed| typed.text.as_str());
    let tone = match typed == id {
        true => Tone::Given,
        false => Tone::Unsaved,
    };
    let id = field("id", typed, tone)
        .on_input(Message::Typed)
        .on_submit(Message::Entered)
        .width(Fill);
    // a node is on where its file says nothing, so switching it on takes `enabled` out
    let off = |is_on: bool| (!is_on).then(|| json!(false));
    let switch = card
        .has_switch
        .then(|| {
            let switch = toggler(card.is_enabled)
                .on_toggle(move |is_on| Message::Edit(card.put("/enabled", off(is_on))));
            help.of(
                switch,
                "Switches the node off, or on again: one that is off hands its first input on as \
                 it is, and writes nothing.",
            )
        });
    let list = card
        .spot
        .list
        .clone();
    let cross =
        signed(Sign::Cross, false).on_press(Message::Edit(Edit::Remove(list, vec![card.spot.at])));
    row![
        help.of(
            leave(id, Message::Left),
            "The id of the node, by which others read its frame. A new one is given with Enter, or \
             when the field is left."
        ),
        switch,
        help.of(cross, "Removes the node from the file.")
    ]
    .spacing(GAP)
    .align_y(Center)
}
