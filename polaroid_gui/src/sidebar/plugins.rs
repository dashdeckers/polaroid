//! The plugins found for the file: how each stands, what it brings, and a person's word.

mod entry;

use std::iter;

use iced::widget::{Text, button, column, row, space, text};
use iced::{Center, Element, Widget};
use polaroid_core::Name;
use polaroid_iced::theme::field::PAD;
use polaroid_iced::theme::{self, size, spacing};
use polaroid_work::Known;

use self::entry::entry;
use super::{Drawn, finds, is_open};
use crate::Message;

/// Returns `said` in the small quiet letters of what stands beside what matters.
fn quiet<'a>(said: impl text::IntoFragment<'a>) -> Text<'a> {
    text(said)
        .size(size::NOTE)
        .style(theme::text::muted)
}

/// Returns the plugins `known` that lie open or that the search finds as the sidebar is `drawn`,
/// by their names or by what they bring, each as an entry, then what was found that is no plugin.
pub fn view<'a>(
    known: &'a Known,
    drawn: Drawn<'a>,
) -> Element<'a, Message> {
    let Drawn {
        state,
        document,
        help,
        ..
    } = drawn;
    let look = button(text("look again").size(size::NOTE))
        .padding(PAD)
        .style(theme::button::icon)
        .on_press(Message::Look);
    let head = row![
        text("Plugins").size(size::HEADING),
        space::horizontal(),
        help.of(
            look,
            "Looks for plugins again, after one was added, removed or built again. What was run \
             stays, unless the plugins have changed.",
        ),
    ]
    .align_y(Center);
    let entries = known
        .libraries
        .iter()
        .filter_map(|library| {
            let name = library
                .name
                .as_str();
            // what a plugin brings is called `<plugin>.<name>`
            let key = Name::from(format!("{name}.").as_str());
            let own = |full: &&str| full.starts_with(key.as_str());
            let kernels: Vec<&str> = known
                .kernels
                .iter()
                .filter(|(_, options)| options.is_ok())
                .map(|(kernel, _)| kernel.as_str())
                .filter(own)
                .collect();
            let groups: Vec<&str> = known
                .groups
                .keys()
                .map(String::as_str)
                .filter(own)
                .collect();
            let is_open = is_open(document, &key);
            let brought = kernels
                .iter()
                .chain(&groups)
                .copied();
            let is_listed = is_open || finds(&state.query, iter::once(name).chain(brought));
            is_listed.then(|| entry(library, &key, is_open, (kernels, groups), help))
        });
    let unused = known
        .unused
        .iter()
        .map(|line| quiet(line).boxed());
    column![head]
        .extend(entries)
        .extend(unused)
        .spacing(spacing::S)
        .boxed()
}
