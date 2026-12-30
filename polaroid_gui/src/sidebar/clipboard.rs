//! The Clipboard list of the sidebar: what was copied, the newest first, each with its time.

use iced::widget::{button, column, mouse_area, row, space, text};
use iced::{Center, Element, Fill, Widget};
use polaroid_iced::theme::field::Tone;
use polaroid_iced::theme::{self, size, spacing};
use polaroid_iced::{Help, Sign, field, leave, signed};

use super::{Message, State, finds};
use crate::clipboard::{Clipboard, Entry, Message as Clip};

/// The field in which an entry is named as a group, for the program to give it the focus.
pub const NAME: &str = "clipboard-name";

/// Returns the list of `clipboard`: its head, and under it the entry that Paste adds, lit, and
/// each other that the search of `state` finds by the ids of its nodes, the one that is named as a
/// group as the field of that name.
pub fn view<'a>(
    clipboard: &'a Clipboard,
    state: &'a State,
    help: Help,
) -> Element<'a, crate::Message> {
    let head = help.of(
        text("Clipboard").size(size::HEADING),
        "What was copied or cut, the newest first, kept from one session to the next. Paste \
         adds the one that is lit.",
    );
    let fold = help.of(
        signed(Sign::Down, !state.is_folded).on_press(crate::Message::Sidebar(Message::Fold)),
        "Folds the list onto the entry that Paste adds, or lists every entry.",
    );
    let ids = |entry: &'a Entry| {
        entry
            .fragment
            .nodes
            .iter()
            .map(|node| node.id.as_str())
    };
    let named = |name: &'a str, is_free| {
        let tone = match is_free {
            true => Tone::Unsaved,
            false => Tone::Refused,
        };
        let name = field("group", name, tone)
            .id(NAME)
            .on_input(|name| crate::Message::Sidebar(Message::Name(name)))
            .on_submit(crate::Message::Sidebar(Message::Named))
            .width(Fill);
        help.of(
            leave(name, crate::Message::Sidebar(Message::Left)),
            "The name it is kept under as a group of the file. Press Enter to keep it; the \
             border is red while the name is empty or another's. Leaving the field keeps \
             nothing.",
        )
    };
    let copied = |nth, entry: &'a Entry| {
        let nodes: Vec<&str> = ids(entry).collect();
        let read = match nodes.as_slice() {
            [a, b, c, _, ..] => format!("{a}, {b}, {c} + {}", nodes.len() - 3),
            _ => nodes.join(", "),
        };
        let line = column![
            text(read).size(size::TEXT),
            text(&entry.time).size(size::NOTE)
        ];
        let line = button(line)
            .padding([spacing::XS, spacing::S])
            .width(Fill)
            .style(theme::button::selected(nth == clipboard.chosen))
            .on_press(crate::Message::Clipboard(Clip::Choose(nth)));
        help.of(
            mouse_area(line).on_right_press(crate::Message::Sidebar(Message::Keep(nth))),
            "The cards copied at this time, by the first of their ids. Press it to have Paste \
             add it. Right-click it to name it, which keeps it as a group of the file.",
        )
    };
    let entry = |(nth, entry): (usize, &'a Entry)| {
        let line = match &state.kept {
            Some((kept, name, is_free)) if *kept == nth => named(name, *is_free),
            _ => copied(nth, entry),
        };
        row![
            line,
            help.of(
                signed(Sign::Cross, false).on_press(crate::Message::Clipboard(Clip::Remove(nth))),
                "Takes it off the clipboard.",
            ),
        ]
        .spacing(spacing::XS)
        .align_y(Center)
        .boxed()
    };
    let entries = clipboard
        .entries
        .iter()
        .enumerate()
        .filter(|(nth, entry)| {
            *nth == clipboard.chosen || !state.is_folded && finds(&state.query, ids(entry))
        })
        .map(entry);
    column![
        row![
            head,
            space::horizontal(),
            fold
        ]
        .align_y(Center),
        column(entries).spacing(spacing::XS)
    ]
    .spacing(spacing::XS)
    .width(Fill)
    .boxed()
}
