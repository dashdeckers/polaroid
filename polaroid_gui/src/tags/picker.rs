//! The picker of tags: a tick for each tag in use, and a field for a new one.

use iced::widget::{checkbox, column, container, mouse_area, popover, row, text};
use iced::{Center, Element, Widget};
use polaroid_iced::theme::field::Tone;
use polaroid_iced::theme::{self, extent, size, spacing};
use polaroid_iced::{field, leave};

use super::{Carrier, Message, NEW, Tags, all, color, dot, ticked};

/// Returns the picker of the tags of `carrier`, where it is the one that is open.
fn picker<'a>(
    tags: Tags<'a>,
    carrier: &Carrier,
) -> Option<Element<'a, Message>> {
    let Tags { state, document } = tags;
    let (_, typed) = state
        .picking
        .as_ref()
        .filter(|(of, _)| of == carrier)?;
    let own = carrier.tags(document);
    let ticks = all(document)
        .into_keys()
        .map(|tag| {
            let is_on = own.contains(&tag);
            let edit = ticked(document, carrier, tag, !is_on);
            row![
                checkbox(is_on).on_toggle(move |_| Message::Edit(edit.clone())),
                dot(color(&document.ui, tag), true),
                text(tag).size(size::TEXT)
            ]
            .spacing(spacing::XS)
            .align_y(Center)
            .boxed()
        });
    let new = field("new tag", typed, Tone::Given)
        .id(NEW)
        .on_input(Message::Typed)
        .on_submit(Message::Entered)
        .width(extent::S);
    let lines = column(ticks)
        .push(leave(new, None).boxed())
        .spacing(spacing::XS);
    Some(
        container(lines)
            .padding(spacing::S)
            .style(theme::container::card)
            .boxed(),
    )
}

/// Returns `content`, under which a right press opens the picker of the tags of `carrier`, and
/// a press beside that closes it; what happens there is told as `on` makes of it.
pub fn popped<'a, Told: Clone + 'static>(
    content: impl Widget<Told> + 'a,
    tags: Tags<'a>,
    carrier: Carrier,
    on: fn(Message) -> Told,
) -> Element<'a, Told> {
    let picker = picker(tags, &carrier).map(|picker| picker.map(on));
    let content = mouse_area(content).on_right_press(on(Message::Pick(Some(carrier))));
    popover(content, picker)
        .position(popover::Position::Bottom)
        .on_close(on(Message::Pick(None)))
        .boxed()
}
