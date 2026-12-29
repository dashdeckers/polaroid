//! The switch of the modes, whose end is the one button once Manual is chosen.

use std::time::Duration;

use iced::Center;
use iced::widget::{container, row, text};
use polaroid_iced::theme::{size, spacing};
use polaroid_iced::{Help, Switch, scrub, switch};

use super::{Stage, figures, title};
use crate::theme::bar::END;
use crate::theme::mode::{self, delay, manual};
use crate::{Command, Message, Mode};

/// Returns the switch with `mode` chosen, the wait of Delay on it, beside Live how many reruns
/// a second it manages, and its end reading Manual, or `stage` once that is chosen, beside how
/// long the newest Run `took`.
pub fn modes<'a>(
    help: Help,
    mode: Mode,
    (wait, rate, took): (Duration, Option<f32>, Option<Duration>),
    stage: Stage,
) -> Switch<'a, Message> {
    // a Check goes before a Run: the button reads Check until the newest file is checked
    let (action, command) = match stage {
        Stage::Stop => ("Stop", Command::Stop),
        Stage::Check => ("Check", Command::Run),
        Stage::Run => ("Run", Command::Run),
    };
    let (end, says) = match mode {
        Mode::Manual => (action, command.says()),
        _ => (
            "Manual",
            "Manual: a Check follows a change, and no Run. Once chosen, this end is a button: \
             Check, once the file is checked Run, and while a Run is out Stop. Beside it, how \
             long the last Run took.",
        ),
    };
    let every = format!("Every {:.1}s", wait.as_secs_f32());
    let every = scrub(title(every)).on_scrub(Message::Wait);
    let beside = |name: &'a str, fine: Option<String>| {
        let fine = fine.map(|fine| text(fine).size(size::FINE));
        let both = row![title(name), fine]
            .spacing(spacing::XS)
            .align_y(Center);
        container(both)
            .align_x(Center)
            .align_y(Center)
    };
    let live = beside("Live", rate.map(|rate| format!("{rate:.0}/s")));
    let took = took.map(|took| format!("{}s", figures(took.as_secs_f64())));
    let end = beside(end, took).width(END);
    // its stops are in the order of the modes
    switch(mode as usize)
        .stop(
            help.of(
                live,
                "Live: a Check follows every change, and a Run of the kept frames that open \
                 cards show, which writes nothing. Beside it, once it reran: how many times a \
                 second it manages to, from a change to the last picture of it.",
            ),
            Message::Mode(Mode::Live),
            mode::live,
        )
        .stop(
            help.of(
                every,
                "Every: a Check follows every change, and a Run of all once there has been none \
                 for this long. Drag it up to wait longer, and down for shorter.",
            ),
            Message::Mode(Mode::Delay),
            delay,
        )
        .button(
            help.of(end, says),
            Message::Mode(Mode::Manual),
            Message::Command(command),
            manual,
        )
}
