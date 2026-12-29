//! The lines of an open card for its ports: a pick for each input, and each of several outputs.

use iced::widget::{button, column, row, space, text};
use iced::{Center, Element, Fill, Widget};
use polaroid_core::FrameId;
use polaroid_iced::theme::field::{PAD, Tone};
use polaroid_iced::theme::{self, size, spacing};
use polaroid_iced::{Sign, pick, signed};
use serde_json::json;

use super::controls::keep;
use super::{Message, labelled};
use crate::Card;
use crate::theme::tile::GAP;

/// Returns a line for each input of `card`: its name, a pick of the frame it reads, and a
/// cross that has it read nothing.
pub fn inputs<'a>(
    card: &'a Card,
    frames: &'a [FrameId],
) -> impl Widget<Message> + 'a {
    // a node reads no frame of its own
    let offered = || {
        frames
            .iter()
            .filter(|frame| frame.node != card.id)
            .cloned()
            .collect()
    };
    let lines = card
        .inputs
        .iter()
        .enumerate()
        .map(move |(nth, input)| {
            let reads = input.reads.clone();
            let tone = match reads {
                Some(_) => Tone::Given,
                None => Tone::Refused,
            };
            let wire = move |frame: FrameId| Message::Edit(card.wire(nth, Some(&frame)));
            let cross = reads
                .is_some()
                .then(|| {
                    signed(Sign::Cross, false)
                        .on_press(Message::Edit(card.wire(nth, None)))
                        .boxed()
                });
            let name = text(&input.name).size(size::NOTE);
            let reads = pick("unwired", reads, offered(), tone, wire);
            labelled(0, name.boxed(), reads.boxed(), cross)
        });
    column(lines).spacing(spacing::XS)
}

/// Returns a line for each output of a `card` of several: its name, which shows it, and its table.
pub fn outputs(card: &Card) -> Option<Element<'_, Message>> {
    let lines = card
        .outputs
        .iter()
        .enumerate()
        .map(|(nth, output)| {
            let name = &output.frame.output;
            let style = match nth == card.shows {
                true => theme::button::filled,
                false => theme::button::icon,
            };
            let show = button(text(name).size(size::NOTE))
                .padding(PAD)
                .style(style)
                .on_press(Message::Edit(card.put("/ui/frame", Some(json!(name)))));
            row![
                space().width(Fill),
                show,
                keep(output)
            ]
            .spacing(GAP)
            .align_y(Center)
            .boxed()
        });
    let lines = column(lines).spacing(spacing::XS);
    (card.outputs.len() > 1).then(|| lines.boxed())
}
