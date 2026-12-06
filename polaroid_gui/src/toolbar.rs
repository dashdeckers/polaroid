//! The bar over the canvas: Names and Help, then the modes, Reload and Clear, and the files.

mod mode;

use std::sync::LazyLock;
use std::time::Duration;

use iced::widget::button::{Status, Style};
use iced::widget::text::IntoFragment;
use iced::widget::{Button, Text, button, column, container, row, rule, space, text};
use iced::{Center, Element, Fill, Theme, Widget};
use polaroid_iced::theme::button::{Segment, filled, segment, selected, tonal};
use polaroid_iced::theme::{control, size, spacing, stroke};
use polaroid_iced::{Help, Sign, signed};

use self::mode::modes;
use crate::theme::bar::HEIGHT;
use crate::{Command, Message, Mode};

/// What the Help button says: what Help does, and under it the shortcuts.
static INTRO: LazyLock<String> = LazyLock::new(|| {
    let says = Command::Help.says();
    format!("{says}\n\n{}", Command::keys())
});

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
    takes: impl Fn(Command) -> bool,
    is_on: impl Fn(Command) -> bool,
) -> Element<'a, Message> {
    // under Clear in fine print, how much memory what it lets go of takes
    let cleared = column![
        title("Clear"),
        text(bytes(held)).size(size::FINE)
    ]
    .align_x(Center);
    let of = |command: Command, style, at| {
        let named = title(command.name()).boxed();
        does(help, command, named, segment(style, at), takes(command))
    };
    let frames = row![
        of(Command::Reload, tonal, Segment::First),
        does(
            help,
            Command::Clear,
            cleared.boxed(),
            segment(tonal, Segment::Last),
            takes(Command::Clear)
        ),
    ]
    .spacing(spacing::XXS);
    let files = row![
        of(Command::New, tonal, Segment::First),
        of(Command::Load, tonal, Segment::Inner),
        of(Command::Save, filled, Segment::Last),
    ]
    .spacing(spacing::XXS);
    // the other scheme, which a press gives: a moon in the light one, a sun in the dark one
    let other = match is_on(Command::Scheme) {
        true => Sign::Sun,
        false => Sign::Moon,
    };
    let scheme = signed(other, false)
        .width(control::M)
        .height(control::M)
        .style(tonal)
        .on_press(Message::Command(Command::Scheme));
    let bar = row![
        does(
            help,
            Command::Names,
            title("Names").boxed(),
            selected(is_on(Command::Names)),
            true
        ),
        help.of(
            pill(title("Help"))
                .style(selected(is_on(Command::Help)))
                .on_press(Message::Command(Command::Help)),
            INTRO.as_str(),
        ),
        space::horizontal(),
        modes(help, mode, wait, stage),
        frames,
        files,
        help.of(scheme, Command::Scheme.says()),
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

/// Returns the pill that does `command` where it `is_taken`, and says what it is for under Help.
fn does<'a>(
    help: Help,
    command: Command,
    content: Element<'a, Message>,
    style: impl Fn(&Theme, Status) -> Style + 'a,
    is_taken: bool,
) -> Element<'a, Message> {
    let pressed = is_taken.then_some(Message::Command(command));
    help.of(
        pill(content)
            .style(style)
            .on_press_maybe(pressed),
        command.says(),
    )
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
