//! The list of the tags in use: each to rename, to give another colour, or to take off everything.

use iced::widget::{button, column, row, text};
use iced::{Center, Element, Fill, Widget};
use polaroid_core::Document;
use polaroid_iced::theme::field::Tone;
use polaroid_iced::theme::{self, size, spacing};
use polaroid_iced::{Sign, field, leave, signed};

use super::{Message, State, all, color, dot, repainted, retagged};
use crate::sidebar::finds;

/// Returns a line for each tag in use that `query` finds, with its dot, its name, how many carry
/// it and its cross.
pub fn list<'a>(
    state: &'a State,
    document: &'a Document,
    query: &str,
) -> Element<'a, Message> {
    let lines = all(document)
        .into_iter()
        .filter(|(tag, _)| finds(query, [*tag]))
        .map(|(tag, carried)| {
            let typed = state
                .naming
                .as_ref()
                .filter(|(of, text)| of == tag && text != tag);
            let (shown, tone) = match typed {
                Some((_, text)) => (text.as_str(), Tone::Unsaved),
                None => (tag, Tone::Given),
            };
            let name = field("tag", shown, tone)
                .on_input(move |text| Message::Named(tag.to_owned(), text))
                .on_submit(Message::Renamed)
                .width(Fill);
            let hue = button(dot(color(&document.ui, tag), true))
                .style(theme::button::icon)
                .on_press(Message::Edit(repainted(document, tag)));
            let off = retagged(document, tag, None).map(Message::Edit);
            row![
                hue,
                leave(name, Message::Left),
                text(carried).size(size::NOTE),
                signed(Sign::Cross, false).on_press_maybe(off)
            ]
            .spacing(spacing::XS)
            .align_y(Center)
            .boxed()
        });
    column(lines)
        .spacing(spacing::XS)
        .boxed()
}
