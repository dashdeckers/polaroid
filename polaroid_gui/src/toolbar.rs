//! The bar over the canvas: Names and Help, then the modes, Reload and Clear, and the files.

mod mode;

use std::time::Duration;

use iced::widget::text::IntoFragment;
use iced::widget::{Button, Text, button, column, container, row, rule, space, text};
use iced::{Center, Element, Fill, Widget};
use polaroid_iced::theme::button::{Segment, filled, segment, selected, tonal};
use polaroid_iced::theme::{control, size, spacing, stroke};
use polaroid_iced::{Help, Sign, signed};

use self::mode::modes;
use crate::theme::bar::HEIGHT;
use crate::{Message, Mode};

/// What the editor is, and what is done in it that no button does: what the Help button says.
const INTRO: &str = "\
A pipeline is a chain of nodes, each a card: it reads the frames of the cards wired into it, and \
gives one on, or several by name. Drag from a dot on the right of a card to a dot on the left of \
another to wire them, and right-click that dot to unwire it. Drag the background to pan, and \
scroll to zoom; scroll with Ctrl to pan down, and with Shift too to pan across. A card is its \
tile until a double-click on it, or its arrow, lays it open, and the same closes it. Drag a card \
to move it, and an open one by its corner to resize it.

While Help is on, everything says what it is for when the cursor rests on it. Press Help again \
to turn that off.";

/// What the button of the bar reads: what a press of it would do, or what is awaited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The newest file is not checked yet, so there is nothing to run.
    Check,
    Run,
    /// A collect is out.
    Stop,
}

/// Returns the bar: Names and Help, then the switch, Reload and Clear, the files, the sun or moon.
pub fn view<'a>(
    help: Help,
    mode: Mode,
    wait: Duration,
    stage: Stage,
    held: u64,
    is_dark: bool,
    is_unsaved: bool,
) -> Element<'a, Message> {
    // Stop comes first, so that neither ends a Run in the middle of writing
    let reload = (stage == Stage::Run).then_some(Message::Reload);
    let clear = (held > 0 && stage != Stage::Stop).then_some(Message::Clear);
    // under Clear in fine print, how much memory what it lets go of takes
    let cleared = column![
        title("Clear"),
        text(bytes(held)).size(size::FINE)
    ]
    .align_x(Center);
    let frames = row![
        help.of(
            pill(title("Reload"))
                .style(segment(tonal, Segment::First))
                .on_press_maybe(reload),
            "Runs everything again from the files on disk, whatever the runner held before.",
        ),
        help.of(
            pill(cleared)
                .style(segment(tonal, Segment::Last))
                .on_press_maybe(clear),
            "Lets go of all that the runner holds, which takes this much memory. Nothing is \
             computed again until the mode next asks.",
        ),
    ]
    .spacing(spacing::XXS);
    let files = row![
        help.of(
            pill(title("New"))
                .style(segment(tonal, Segment::First))
                .on_press(Message::New),
            "Starts an empty pipeline in place of this one, in a file that its first Save names. \
             Changes that are not saved are lost.",
        ),
        help.of(
            pill(title("Load"))
                .style(segment(tonal, Segment::Inner))
                .on_press(Message::Load),
            "Opens the pipeline of another file in place of this one. Changes that are not saved \
             are lost.",
        ),
        help.of(
            pill(title("Save"))
                .style(segment(filled, Segment::Last))
                .on_press_maybe(is_unsaved.then_some(Message::Save)),
            "Writes the pipeline to its file, if it was changed since.",
        ),
    ]
    .spacing(spacing::XXS);
    // the other scheme, which a press gives: a moon in the light one, a sun in the dark one
    let (other, says) = match is_dark {
        true => (
            Sign::Sun,
            "Light mode: switches the editor to its light colours, for this session. The file \
             is not changed.",
        ),
        false => (
            Sign::Moon,
            "Dark mode: switches the editor to its dark colours, for this session. The file is \
             not changed.",
        ),
    };
    let scheme = signed(other, false)
        .width(control::M)
        .height(control::M)
        .style(tonal)
        .on_press(Message::Scheme);
    let bar = row![
        // Names takes no press while there is no sidebar
        pill(title("Names")).style(tonal),
        help.of(
            pill(title("Help"))
                .style(selected(help.0))
                .on_press(Message::Help),
            INTRO,
        ),
        space::horizontal(),
        modes(help, mode, wait, stage),
        frames,
        files,
        help.of(scheme, says),
    ]
    // close enough that the whole row fits a window 800 wide
    .spacing(spacing::S)
    .padding([0.0, spacing::S])
    .align_y(Center)
    .height(Fill);
    container(column![
        bar,
        rule::horizontal(stroke::THIN)
    ])
    .height(HEIGHT)
    .boxed()
}

/// Returns a button of the bar around `content`, as tall as a pill.
fn pill<'a>(content: impl Widget<Message> + 'a) -> Button<'a, Message> {
    let content = container(content).center_y(Fill);
    button(content.boxed())
        .height(control::M)
        .padding([0.0, spacing::S])
}

/// Returns what a pill of the bar reads.
fn title<'a>(label: impl IntoFragment<'a>) -> Text<'a> {
    text(label)
        .size(size::TITLE)
        .center()
}

/// Returns a count of bytes in the unit that keeps it short, as `1.5 MB`.
pub fn bytes(count: u64) -> String {
    let larger = ["kB", "MB", "GB", "TB"];
    let (scaled, unit) = larger
        .into_iter()
        .fold((count as f64, "B"), |(scaled, unit), larger| {
            match scaled >= 1000.0 {
                true => (scaled / 1000.0, larger),
                false => (scaled, unit),
            }
        });
    match unit {
        "B" => format!("{count} B"),
        _ => format!("{scaled:.1} {unit}"),
    }
}
