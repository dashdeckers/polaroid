//! The switch of the modes, whose end is the one button once Manual is chosen.

use std::time::Duration;

use polaroid_iced::{Help, Switch, scrub, switch};

use super::{Stage, title};
use crate::theme::mode::{delay, live, manual};
use crate::{Message, Mode};

/// Returns the switch with `mode` chosen, the `wait` of Delay on it, and its end reading `stage`.
pub fn modes<'a>(
    help: Help,
    mode: Mode,
    wait: Duration,
    stage: Stage,
) -> Switch<'a, Message> {
    // a Check goes before a Run: the button reads Check until the newest file is checked
    let (action, pressed, says) = match stage {
        Stage::Stop => (
            "Stop",
            Message::Stop,
            "Stops the Run that is under way, and the mode is Manual then. All that the runner \
             held goes with it; a Check that is out goes on.",
        ),
        Stage::Check => (
            "Check",
            Message::Check,
            "Manual: a Check follows a change, and no Run. Check asks for the Check again; once \
             the file is checked, this button is Run.",
        ),
        Stage::Run => (
            "Run",
            Message::Run,
            "Manual: a Check follows a change, and no Run. Run computes the frames the file \
             keeps and writes its files.",
        ),
    };
    // the end is that button once Manual is chosen, and Stop in every mode while a Run is out
    let (end, chosen, says) = match mode == Mode::Manual || stage == Stage::Stop {
        true => (action, pressed.clone(), says),
        false => (
            "Manual",
            Message::Mode(Mode::Manual),
            "Manual: a Check follows a change, and no Run. Once chosen, this end is a button: \
             Check, and once the file is checked, Run.",
        ),
    };
    // dragged up it waits longer, and down again shorter
    let every = format!("Every {:.1} s", wait.as_secs_f32());
    let every = scrub(title(every)).on_scrub(Message::Wait);
    // its stops are in the order of the modes
    switch(mode as usize)
        .stop(
            help.of(
                title("Live"),
                "Live: a Check follows every change, and a Run of the kept frames that open \
                 cards show, which writes nothing.",
            ),
            Message::Mode(Mode::Live),
            live,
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
        .button(help.of(title(end), says), chosen, pressed, manual)
}
