//! What can be done with the checkpoint that is chosen: gone to, named, and deleted.

use iced::widget::text::Wrapping;
use iced::widget::{Button, button, column, row, rule, scrollable, text};
use iced::{Center, Element, Fill, Shrink, Theme, Widget};
use polaroid_history::Checkpoint;
use polaroid_iced::theme::field::{PAD, Tone};
use polaroid_iced::theme::{self, extent, font, size, spacing, stroke};
use polaroid_iced::{Help, Sign, field, leave, signed};

use super::{Act, Message, State};

/// The field in which a branch or a label is named, for the program to give it the focus.
pub const NAME: &str = "history-name";

/// Returns what `checkpoint` is, its names, and what can be done with it or is asked before.
pub fn view<'a>(
    state: &'a State,
    checkpoint: &'a Checkpoint,
    is_changed: bool,
    help: Help,
) -> Element<'a, Message> {
    let ask = |act| Message::Ask(Some(act));
    let branches = checkpoint
        .branches
        .iter()
        .map(|name| {
            let rename = Act::Rename(name.clone(), name.clone());
            let delete = Act::DeleteBranch(name.clone());
            row![
                help.of(
                    // a long name leaves room for the cross
                    word(name, theme::button::tonal)
                        .on_press(ask(rename))
                        .width(Shrink.max(extent::M)),
                    "A branch that ends at this checkpoint. A press renames it.",
                ),
                help.of(
                    signed(Sign::Cross, false).on_press(ask(delete)),
                    "Deletes the branch, with every checkpoint that nothing else leads to.",
                )
            ]
            .align_y(Center)
            .boxed()
        });
    let labels = checkpoint
        .labels
        .iter()
        .map(|name| {
            let delete = Act::DeleteLabel(name.clone());
            row![
                text(name)
                    .size(size::NOTE)
                    .width(Shrink.max(extent::M)),
                help.of(
                    signed(Sign::Cross, false).on_press(ask(delete)),
                    "Deletes the label. The checkpoint stays.",
                )
            ]
            .align_y(Center)
            .boxed()
        });
    let is_other = is_changed || state.here() != Some(checkpoint);
    let offers = row![
        help.of(
            word("Go there", theme::button::filled)
                .on_press_maybe(is_other.then_some(Message::Go(checkpoint.id))),
            "Shows the pipeline as it was at this checkpoint. What changed since the checkpoint \
             here is kept as a checkpoint first. The file on disk changes with the next Save.",
        ),
        help.of(
            word("New branch", theme::button::tonal).on_press(ask(Act::Begin(String::new()))),
            "Begins a branch at this checkpoint, under a name that you type.",
        ),
        help.of(
            word("Label", theme::button::tonal).on_press(ask(Act::Label(String::new()))),
            "Puts a name on this checkpoint, which stays on it.",
        ),
        help.of(
            word("Delete", theme::button::danger).on_press(ask(Act::Delete)),
            "Deletes this checkpoint with its labels. What was set after it stays.",
        ),
    ]
    .spacing(spacing::XS)
    .wrap();
    let next = state
        .asked
        .as_ref()
        .map_or_else(|| offers.boxed(), |act| asks(act, help));
    column![
        rule::horizontal(stroke::THIN),
        scrollable(
            text(&checkpoint.message)
                .font(font::BOLD)
                .wrapping(Wrapping::WordOrGlyph)
        )
        .spacing(spacing::XS)
        .width(Fill)
        .height(Shrink.max(extent::S)),
        text(&checkpoint.time)
            .size(size::NOTE)
            .style(theme::text::muted),
        row(branches.chain(labels))
            .spacing(spacing::S)
            .align_y(Center)
            .wrap(),
        next
    ]
    .spacing(spacing::S)
    .boxed()
}

/// Returns what is asked before `act` is done: a name, or whether it is meant.
fn asks(
    act: &Act,
    help: Help,
) -> Element<'_, Message> {
    let named = |of, name| {
        let name = field(of, name, Tone::Given)
            .id(NAME)
            .on_input(Message::Name)
            .on_submit(Message::Do)
            .width(Fill);
        leave(name, None).boxed()
    };
    let (asked, does) = match act {
        Act::Begin(name) => (named("Name of the new branch", name), "Begin"),
        Act::Label(name) => (named("Name of the label", name), "Label"),
        Act::Rename(_, name) => (named("Name of the branch", name), "Rename"),
        Act::DeleteBranch(name) => {
            let asked = text!(
                "Delete the branch {name} for good, with every checkpoint that only it leads to?"
            );
            (asked.boxed(), "Delete")
        }
        Act::DeleteLabel(name) => (text!("Delete the label {name}?").boxed(), "Delete"),
        Act::Delete => (text("Delete this checkpoint for good?").boxed(), "Delete"),
    };
    let (style, says): (fn(&Theme, button::Status) -> button::Style, _) = match act {
        Act::Begin(_) | Act::Label(_) | Act::Rename(..) => {
            (theme::button::filled, "Enter does it too.")
        }
        _ => (theme::button::danger, "Undo does not bring it back."),
    };
    let answers = row![
        help.of(word(does, style).on_press(Message::Do), says),
        help.of(
            word("Cancel", theme::button::tonal).on_press(Message::Ask(None)),
            "Leaves everything as it is.",
        ),
    ];
    column![
        asked,
        answers.spacing(spacing::XS)
    ]
    .spacing(spacing::XS)
    .boxed()
}

/// Returns a button that reads `label`, with no message.
fn word<'a>(
    label: &'a str,
    style: impl Fn(&Theme, button::Status) -> button::Style + 'a,
) -> Button<'a, Message> {
    let label = text(label).size(size::NOTE);
    button(label.boxed())
        .padding(PAD)
        .style(style)
}
