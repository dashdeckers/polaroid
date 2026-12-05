//! The bar over the canvas: the switch of the modes, the button that runs or stops, and Clear.

use std::time::Duration;

use iced::widget::{button, container, row, space, text};
use iced::{Center, Element, Fill, Widget};
use polaroid_iced::theme::{self, size, spacing};

use crate::theme::bar::HEIGHT;
use crate::{Message, Mode};

/// What the button of the bar reads: what a press of it would do, or what is awaited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The newest file is not checked yet, so there is nothing to run.
    Check,
    Run,
    /// A collect is out.
    Stop,
}

/// Returns the bar: the switch with `mode` chosen and the `wait` of Delay on it, the button
/// that reads the `stage`, and Clear with the bytes `held`.
pub fn view<'a>(
    mode: Mode,
    wait: Duration,
    stage: Stage,
    held: u64,
) -> Element<'a, Message> {
    let said = |label: String| text(label).size(size::TEXT);
    let stop = |to: Mode, label: String| {
        let style = match to == mode {
            true => theme::button::filled,
            false => theme::button::icon,
        };
        pill(said(label), Some(Message::Mode(to))).style(style)
    };
    let switch = row![
        stop(Mode::Live, "Live".to_owned()),
        stop(Mode::Delay, format!("Every {:.1} s", wait.as_secs_f32())),
        stop(Mode::Manual, "Manual".to_owned()),
    ];
    let (label, on_press) = match stage {
        Stage::Check => ("Check", None),
        Stage::Run => ("Run", Some(Message::Run)),
        Stage::Stop => ("Stop", Some(Message::Stop)),
    };
    // Manual has the one button, and the other modes collect by themselves and only stop
    let run = (mode == Mode::Manual || stage == Stage::Stop)
        .then(|| pill(said(label.to_owned()), on_press).style(theme::button::filled));
    // Stop comes first, so that Clear never ends a Run in the middle of writing
    let is_clearable = held > 0 && stage != Stage::Stop;
    // the bytes the runner holds, in fine print
    let held = (held > 0).then(|| text(bytes(held)).size(size::FINE));
    let clear = row![said("Clear".to_owned()), held]
        .spacing(spacing::XS)
        .align_y(Center);
    let clear = pill(clear, is_clearable.then_some(Message::Clear)).style(theme::button::icon);
    container(
        row![
            switch,
            run,
            space::horizontal(),
            clear
        ]
        .spacing(spacing::M),
    )
    .padding([0.0, spacing::S])
    .align_y(Center)
    .width(Fill)
    .height(HEIGHT)
    .boxed()
}

/// Returns a button of the bar around `label`, which takes a press where it tells something.
fn pill<'a>(
    label: impl Widget<Message> + 'a,
    on_press: Option<Message>,
) -> button::Button<'a, Message> {
    button(label._boxed())
        .padding([spacing::XS, spacing::M])
        .on_press_maybe(on_press)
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
