//! The Clipboard list of the sidebar: what was copied, the newest first, each with its time.

use iced::widget::{button, column, mouse_area, row, text};
use iced::{Center, Element, Fill, Widget};
use polaroid_iced::theme::{self, control, size, spacing};
use polaroid_iced::{Help, Sign, signed};

use super::finds;
use crate::clipboard::{Clipboard, Entry, Message};

/// Returns the list of `clipboard`: its head, and under it each entry that `query` finds by the
/// ids of its nodes, the one that Paste adds lit.
pub fn view<'a>(
    clipboard: &'a Clipboard,
    query: &str,
    help: Help,
) -> Element<'a, Message> {
    let head = help.of(
        mouse_area(text("Clipboard").size(size::HEADING)).on_right_press(Message::Empty),
        "What was copied or cut, the newest first, kept from one session to the next. Paste \
         adds the one that is lit. Right-click here to empty the list.",
    );
    let ids = |entry: &'a Entry| {
        entry
            .fragment
            .nodes
            .iter()
            .map(|node| node.id.as_str())
    };
    let entry = |(nth, entry): (usize, &'a Entry)| {
        let nodes: Vec<&str> = ids(entry).collect();
        let line = column![
            text(nodes.join(", ")).size(size::TEXT),
            text(&entry.time).size(size::NOTE)
        ];
        let line = button(line)
            .padding([spacing::XS, spacing::S])
            .width(Fill)
            .style(theme::button::selected(nth == clipboard.chosen))
            .on_press(Message::Choose(nth));
        row![
            help.of(
                line,
                "The cards copied at this time, by their ids. Press it to have Paste add it.",
            ),
            help.of(
                signed(Sign::Cross, false).on_press(Message::Remove(nth)),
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
        .filter(|(_, entry)| finds(query, ids(entry)))
        .map(entry);
    column![
        row![head]
            .height(control::S)
            .align_y(Center),
        column(entries).spacing(spacing::XS)
    ]
    .spacing(spacing::XS)
    .width(Fill)
    .boxed()
}
