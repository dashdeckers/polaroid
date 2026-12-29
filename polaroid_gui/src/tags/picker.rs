//! The picker of tags: a tick for each tag in use, and a field for a new one.

use iced::widget::column;
use iced::{Element, Widget};
use polaroid_core::Document;
use polaroid_iced::theme::field::Tone;
use polaroid_iced::theme::{extent, spacing};
use polaroid_iced::{field, leave};

use super::{Carrier, Message, NEW, State, all, color, tick, ticked};

/// Returns the picker of the tags of `carrier`, with what is typed there for a new one.
pub fn picker<'a>(
    state: &'a State,
    document: &'a Document,
    carrier: &Carrier,
) -> Element<'a, Message> {
    let own = carrier.tags(document);
    let ticks = all(document)
        .into_keys()
        .map(|tag| {
            let is_on = own.contains(&tag);
            let edit = ticked(document, carrier, tag, !is_on);
            tick(is_on, color(&document.ui, tag), tag, Message::Edit(edit))
        });
    let new = field("new tag", &state.typed, Tone::Given)
        .id(NEW)
        .on_input(Message::Typed)
        .on_submit(Message::Entered);
    column(ticks)
        .push(leave(new, None).boxed())
        .spacing(spacing::XS)
        .width(extent::S)
        .boxed()
}
