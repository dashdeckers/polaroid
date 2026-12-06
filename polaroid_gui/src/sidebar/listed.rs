//! A list of the sidebar as it is drawn: its head, and under it its entries that the search finds.

use iced::widget::{button, column, row, space, text};
use iced::{Center, Element, Fill, Widget};
use polaroid_core::{Document, Name, Pointer};
use polaroid_edit::{Edit, Place, Root};
use polaroid_iced::Help;
use polaroid_iced::theme::field::PAD;
use polaroid_iced::theme::{self, control, size, spacing};
use serde_json::Value;

use super::{List, Message, State, entry};

/// Checks whether `name` has every word of `query`, in either case.
pub fn finds(
    query: &str,
    name: &str,
) -> bool {
    let name = name.to_lowercase();
    query
        .split_whitespace()
        .all(|word| name.contains(&word.to_lowercase()))
}

/// Returns `list` of `document`: its head, and under it each entry that the search finds.
pub fn view<'a>(
    list: List,
    state: &'a State,
    document: &'a Document,
    help: Help,
) -> Element<'a, Message> {
    let (title, _, adds, says) = list.line();
    let small = |label: &'static str| {
        button(text(label).size(size::NOTE))
            .padding(PAD)
            .style(theme::button::icon)
    };
    // the file keeps that a list is by name in its `ui`, under the title of the list
    let key = title.to_lowercase();
    let is_sorted = !document.ui["sorted"][key.as_str()].is_null();
    let at = Pointer::from("/ui/sorted").join(&key);
    let (order, other) = match is_sorted {
        true => ("a–z", None),
        false => ("file", Some(Value::Bool(true))),
    };
    let sort = Edit::Put(
        Place {
            root: Root::File,
            at,
        },
        other,
    );
    let head = row![
        help.of(text(title).size(size::HEADING), says),
        space::horizontal(),
        help.of(
            small(order).on_press(Message::Edit(sort)),
            "The order of this list: as in the file, or by name. Press it for the other.",
        ),
        adds.map(|_| help.of(
            small("+").on_press(Message::Add(list)),
            "Adds an empty one, under a name that is free.",
        )),
    ]
    .spacing(spacing::XS)
    .height(control::S)
    .align_y(Center);
    let mut names: Vec<&Name> = list
        .names(document)
        .into_iter()
        .filter(|name| finds(&state.query, name.as_str()))
        .collect();
    if is_sorted {
        names.sort_by_key(|name| {
            name.as_str()
                .to_lowercase()
        });
    }
    // in the order of the file and with all of it listed, the grip moves an entry in it
    let is_ordered = !is_sorted
        && state
            .query
            .trim()
            .is_empty();
    let entries = names
        .into_iter()
        .map(|name| entry::view(state, list, name, is_ordered, help));
    column![
        head,
        column(entries).spacing(spacing::XS)
    ]
    .spacing(spacing::XS)
    .width(Fill)
    .boxed()
}
