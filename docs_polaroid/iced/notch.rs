//! A field that tells its notches: of the arrow keys and of the wheel, while it has the focus.

use iced::event::Status;
use iced::keyboard::key::Named;
use iced::keyboard::{self, Modifiers};
use iced::mouse::ScrollDelta;
use iced::{Element, Event, Widget};
use polaroid_iced::theme::field::Tone;
use polaroid_iced::{field, notch};

use super::{Result, simulator};

/// What a field tells in these tests.
#[derive(Clone, Debug, PartialEq)]
enum Message {
    Typed(String),
    Notched(i32),
}

/// Returns a field that holds `2`, whose notches tell their number if they are `told` at all.
fn turned<'a>(is_told: bool) -> Element<'a, Message> {
    let field = field("n", "2", Tone::Given).on_input(Message::Typed);
    notch(field, move |notches| {
        is_told.then_some(Message::Notched(notches))
    })
    .boxed()
}

/// One notch of the wheel, up.
const UP: ScrollDelta = ScrollDelta::Lines { x: 0.0, y: 1.0 };

#[test]
fn a_field_tells_the_notches_of_the_arrow_keys_and_of_the_wheel_over_it_ten_for_one_with_shift()
-> Result {
    let mut simulator = simulator(turned(true));
    simulator.click("2")?;
    simulator.tap_key(Named::ArrowUp);
    simulator.tap_key(Named::ArrowDown);
    // the cursor is still over the field, and what it tells is no one else's
    assert_eq!(simulator.scroll(UP), Status::Captured);
    let shift = keyboard::Event::ModifiersChanged(Modifiers::SHIFT);
    simulator.simulate([Event::Keyboard(shift)]);
    simulator.tap_key(Named::ArrowDown);
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    let notched = [1, -1, 1, -10].map(Message::Notched);
    assert_eq!(told, notched);
    Ok(())
}

#[test]
fn without_the_focus_and_where_a_notch_tells_nothing_the_wheel_and_the_keys_are_as_ever() -> Result
{
    let mut simulator = simulator(turned(true));
    simulator.point_at((20.0, 20.0));
    simulator.tap_key(Named::ArrowUp);
    simulator.scroll(UP);
    // with the focus, and the cursor off the field, the wheel is not the field's
    simulator.click("2")?;
    simulator.point_at((20.0, 500.0));
    assert_eq!(simulator.scroll(UP), Status::Ignored);
    assert_eq!(
        simulator
            .into_messages()
            .count(),
        0
    );
    let mut silent = super::simulator(turned(false));
    silent.click("2")?;
    silent.tap_key(Named::ArrowUp);
    silent.typewrite("1");
    let told: Vec<Message> = silent
        .into_messages()
        .collect();
    assert!(matches!(told.as_slice(), [Message::Typed(_)]));
    Ok(())
}
