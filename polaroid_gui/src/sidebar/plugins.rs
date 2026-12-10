//! The plugins found for the file: how each stands, what it brings, and a person's word.

mod entry;

use std::path::Path;

use iced::widget::text::{Ellipsis, Wrapping};
use iced::widget::{Text, button, column, row, space, text};
use iced::{Center, Element, Font, Widget};
use polaroid_iced::Help;
use polaroid_iced::theme::field::PAD;
use polaroid_iced::theme::{self, size, spacing};
use polaroid_work::Known;

use self::entry::entry;
use super::{Message, State, finds};

/// Returns `said` in the small quiet letters of what stands beside what matters.
fn quiet<'a>(said: impl text::IntoFragment<'a>) -> Text<'a> {
    text(said)
        .size(size::NOTE)
        .style(theme::text::muted)
}

/// Returns `path` in small letters on one line, which keeps its end where it is too long.
fn place<'a>(path: &'a Path) -> Text<'a> {
    text(path.to_string_lossy())
        .size(size::NOTE)
        .font(Font::MONOSPACE)
        .wrapping(Wrapping::None)
        .ellipsis(Ellipsis::Start)
}

/// Returns the plugins `known` that the search of `state` finds, each as an entry, then what
/// was found that is no plugin, and where plugins are looked for.
pub fn view<'a>(
    known: &'a Known,
    state: &'a State,
    help: Help,
) -> Element<'a, Message> {
    let look = button(text("look again").size(size::NOTE))
        .padding(PAD)
        .style(theme::button::icon)
        .on_press(Message::Look);
    let head = row![
        text("Plugins").size(size::HEADING),
        space::horizontal(),
        help.of(
            look,
            "Looks for plugins again, after one was put into a directory below or taken out \
             of it: the file is opened anew in new workers.",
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
            let is_open = state
                .plugins
                .contains(&library.name);
            entry(known, library, is_open, help)
        });
    let unused = known
        .unused
        .iter()
        .map(|line| quiet(line).boxed());
    let places = known
        .directories
        .iter()
        .map(|directory| place(directory).boxed());
    let looked = help.of(
        quiet("A plugin is a directory in one of"),
        "The plugins directories, in the order they are looked in: beside the pipeline file, \
         yours, and the program's. A plugin beside the file waits for your word; one in the \
         other two loads by itself. To add a plugin, put its directory into one of them, and \
         to remove it, take it out; then look again.",
    );
    column![head]
        .extend(entries)
        .extend(unused)
        .push(
            column![looked]
                .extend(places)
                .boxed(),
        )
        .spacing(spacing::S)
        .boxed()
}
