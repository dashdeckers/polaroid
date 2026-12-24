//! What wraps a widget under a simulator: the widget keeps its tree, and with it the focus.

use iced::mouse::Interaction;
use polaroid_iced::theme::field::Tone;
use polaroid_iced::{apart, field, hold, leave, pointing, reserve};

use super::{Result, focused, simulator};

#[test]
fn a_field_keeps_the_focus_when_what_wraps_it_comes_or_goes() -> Result {
    let typed = || field::<()>("id", "", Tone::Given).on_input(|_| ());
    let mut simulator = simulator(typed());
    simulator.click("id")?;
    // each of them is the field's own tree, so what the field holds there is held on
    let mut simulator = simulator
        .rebuild(apart(typed()))
        .rebuild(hold(typed()))
        .rebuild(pointing(typed(), Interaction::Pointer))
        .rebuild(reserve(typed(), |_, _| false))
        .rebuild(leave(typed(), None))
        .rebuild(typed());
    assert_eq!(focused(&mut simulator), 1);
    Ok(())
}
