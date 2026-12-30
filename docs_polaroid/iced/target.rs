//! A target: it tells that the pointer moves over it and that the button is let go on it.

use iced::widget::{container, text};
use polaroid_iced::theme::field::Tone;
use polaroid_iced::{field, target};

use super::{focused, left, moved, simulator};

/// What a test is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Told {
    /// The pointer moves over the target.
    Over,
    /// The button was let go on it.
    Dropped,
    /// The button was let go on a target around it.
    Around,
    /// A letter was typed into the field.
    Typed,
}

#[test]
fn a_target_tells_that_the_pointer_moves_over_it_and_that_the_button_is_let_go_on_it() {
    let face = container(text("face"))
        .width(100)
        .height(40);
    let mut simulator = simulator(target(face, Some(Told::Over), Some(Told::Dropped)));
    moved(&mut simulator, (20.0, 20.0));
    simulator.simulate([left(false)]);
    // beside it neither is told
    moved(&mut simulator, (20.0, 300.0));
    simulator.simulate([left(false)]);
    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Told::Over, Told::Dropped]);
}

#[test]
fn a_target_that_is_told_nothing_tells_nothing_and_is_the_same_widget() {
    let typed = || field("name", "", Tone::Given).on_input(|_| Told::Typed);
    let mut simulator = simulator(target(typed(), None, None));
    // the field lies along the upper edge of the window, and a press on it gives it the focus
    moved(&mut simulator, (20.0, 10.0));
    simulator.simulate([left(true), left(false)]);
    assert_eq!(
        simulator
            .drain()
            .count(),
        0
    );
    let mut simulator = simulator.rebuild(target(typed(), Some(Told::Over), Some(Told::Dropped)));
    assert_eq!(focused(&mut simulator), 1);
}

#[test]
fn what_a_target_tells_is_not_taken_and_a_target_around_it_tells_after_it() {
    let inner = target(text("face"), None, Some(Told::Dropped));
    let mut simulator = simulator(target(inner, None, Some(Told::Around)));
    moved(&mut simulator, (10.0, 10.0));
    simulator.simulate([left(false)]);
    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Told::Dropped, Told::Around]);
}
