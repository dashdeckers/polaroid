//! The plugins found for the file: how each stands, what it brings, and a person's word.

mod entry;

use iced::widget::{Text, button, column, row, space, text};
use iced::{Center, Element, Widget};
use polaroid_core::Name;
use polaroid_iced::theme::field::PAD;
use polaroid_iced::theme::{self, size, spacing};
use polaroid_work::Known;

use self::entry::entry;
use super::{Drawn, Message, finds, is_open};

/// Returns `said` in the small quiet letters of what stands beside what matters.
fn quiet<'a>(said: impl text::IntoFragment<'a>) -> Text<'a> {
    text(said)
        .size(size::NOTE)
        .style(theme::text::muted)
}

/// Returns the plugins `known` that the search finds as the sidebar is `drawn`, each as an
/// entry, then what was found that is no plugin.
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
        .filter(|library| {
            let name = library
                .name
                .as_str();
            finds(&state.query, [name])
        })
        .map(|library| {
            let key = Name::from(format!("{}.", library.name).as_str());
            entry(known, library, &key, is_open(document, &key), help)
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
