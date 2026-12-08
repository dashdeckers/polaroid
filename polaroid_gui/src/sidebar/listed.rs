//! A list of the sidebar as it is drawn: its head, and under it its entries that the search finds.

use std::iter;

use iced::widget::{button, column, row, space, text};
use iced::{Center, Element, Fill, Widget};
use polaroid_core::{Name, Pointer};
use polaroid_edit::{Edit, Place, Root};
use polaroid_iced::theme::field::PAD;
use polaroid_iced::theme::{self, control, size, spacing};
use serde_json::Value;

use super::{Drawn, List, Message, entry};
use crate::tags::Carrier;

/// Checks whether every word of `query` is in one of `texts`, in either case.
pub fn finds<'a>(
    query: &str,
    texts: impl IntoIterator<Item = &'a str>,
) -> bool {
    let texts: Vec<String> = texts
        .into_iter()
        .map(str::to_lowercase)
        .collect();
    query
        .split_whitespace()
        .all(|word| {
            texts
                .iter()
                .any(|text| text.contains(&word.to_lowercase()))
        })
}

/// Returns `list` as it is `drawn`: its head, and under it each entry that the search finds.
pub fn view<'a>(
    list: List,
    drawn: Drawn<'a>,
) -> Element<'a, Message> {
    let Drawn {
        state,
        document,
        help,
        ..
    } = drawn;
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
        adds.map(|_| help.of(
            small("+").on_press(Message::Add(list)),
            "Adds an empty one, under a name that is free.",
        )),
        // last, where every list has it, so the heads read alike
        help.of(
            small(order).on_press(Message::Edit(sort)),
            "The order of this list: as in the file, or by name. Press it for the other.",
        ),
    ]
    .spacing(spacing::XS)
    .height(control::S)
    .align_y(Center);
    let mut names: Vec<&Name> = list
        .names(document)
        .into_iter()
        .filter(|name| {
            let tags = Carrier::Name((*name).clone()).tags(document);
            finds(&state.query, iter::once(name.as_str()).chain(tags))
        })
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
        .map(|name| entry::view(drawn, list, name, is_ordered));
    column![
        head,
        column(entries).spacing(spacing::XS)
    ]
    .spacing(spacing::XS)
    .width(Fill)
    .boxed()
}
