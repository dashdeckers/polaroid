//! The bar over the canvas: Names and Help, then the modes, Clear, Undo and Redo, and the files.

mod mode;

use std::sync::LazyLock;
use std::time::Duration;

use iced::widget::button::{Status, Style};
use iced::widget::text::IntoFragment;
use iced::widget::{Button, Container, Text, button, column, container, row, rule, space, text};
use iced::{Bottom, Center, Element, Fill, Right, Theme, Widget, padding};
use polaroid_iced::theme::button::{Segment, filled, segment, selected, tonal};
use polaroid_iced::theme::{DESCENT, control, size, spacing, stroke};
use polaroid_iced::{Help, Sign, offered, signed};

use self::mode::modes;
use crate::theme::bar::{HEIGHT, HELD};
use crate::{Command, Message, Mode};

/// What the Help button says: what Help does, under it the shortcuts, and which polaroid this is.
static INTRO: LazyLock<String> = LazyLock::new(|| {
    let (says, keys) = (Command::Help.says(), Command::keys());
    format!("{says}\n\n{keys}\n\npolaroid {}", env!("CARGO_PKG_VERSION"))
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

/// Returns the bar: Names and Help, then the switch, which says the `pace` of its modes, Clear,
/// Undo and Redo, the files, the sun or moon.
pub fn view<'a>(
    help: Help,
    mode: Mode,
    pace: (Duration, Option<f32>, Option<Duration>),
    stage: Stage,
    held: u64,
    takes: impl Fn(Command) -> bool,
    is_on: impl Fn(Command) -> bool,
) -> Element<'a, Message> {
    let held = text(bytes(held))
        .width(HELD)
        .align_x(Right);
    let clear = does(
        help,
        Command::Clear,
        beside("Clear", Some(held)).boxed(),
        tonal,
        takes(Command::Clear),
    );
    let of = |command: Command, style, at| {
        let named = title(command.name()).boxed();
        does(help, command, named, segment(style, at), takes(command))
    };
    let files = row![
        of(Command::New, tonal, Segment::First),
        of(Command::Reset, tonal, Segment::Inner),
        of(Command::Load, tonal, Segment::Inner),
        of(Command::Save, filled, Segment::Last),
    ]
    .spacing(spacing::XXS);
    let step = |command: Command, sign| {
        let pressed = takes(command).then_some(Message::Command(command));
        help.of(offered(sign, pressed), command.says())
    };
    let steps = row![
        step(Command::Undo, Sign::Back),
        step(Command::Redo, Sign::Forward)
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
        modes(help, mode, pace, stage),
        clear,
        steps,
        files,
        help.of(scheme, Command::Scheme.says()),
    ]
    // close enough that the whole row fits a window 800 wide
    .spacing(spacing::XS)
    .padding([0.0, spacing::XS])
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
pub fn pill<'a>(content: impl Widget<Message> + 'a) -> Button<'a, Message> {
    let content = container(content).center_y(Fill);
    button(content.boxed())
        .height(control::M)
        .padding([0.0, spacing::XS])
}

/// Returns what a pill of the bar reads.
pub fn title<'a>(label: impl IntoFragment<'a>) -> Text<'a> {
    text(label)
        .size(size::TITLE)
        .center()
}

/// Returns what a pill of the bar reads that says a `figure` too: in fine print beside `name`, on
/// the same line.
fn beside<'a>(
    name: &'a str,
    figure: Option<Text<'a>>,
) -> Container<'a, Element<'a, Message>> {
    // a row of iced knows no baseline, so the figure is lifted onto that of the name
    let lift = padding::bottom((size::TITLE - size::FINE) * DESCENT);
    let figure = figure.map(|figure| container(figure.size(size::FINE)).padding(lift));
    let both = row![title(name), figure]
        .spacing(spacing::XS)
        .align_y(Bottom);
    container(both.boxed())
        .align_x(Center)
        .align_y(Center)
}

/// Returns `number` in three figures, or whole where it has more: `0.31`, `12.3`, `1234`.
fn figures(number: f64) -> String {
    // from here on, rounding would give a figure more
    let decimals = match number {
        ..9.995 => 2,
        ..99.95 => 1,
        _ => 0,
    };
    format!("{number:.decimals$}")
}

/// Returns a count of bytes in three figures and the unit that needs no more, as `1.50 MB`.
pub fn bytes(count: u64) -> String {
    let larger = ["kB", "MB", "GB", "TB"];
    let (scaled, unit) = larger
        .into_iter()
        .fold((count as f64, "B"), |(scaled, unit), larger| {
            match scaled >= 999.5 {
                true => (scaled / 1000.0, larger),
                false => (scaled, unit),
            }
        });
    match unit {
        "B" => format!("{count} B"),
        _ => format!("{} {unit}", figures(scaled)),
    }
}
