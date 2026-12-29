//! What listens around a widget, under a simulator: what it hears of an event and of the focus.

use iced::Event;
use iced::event::Status;
use iced::keyboard::Event::KeyPressed;
use iced::keyboard::key::Named;
use iced::widget::row;
use polaroid_iced::theme::field::Tone;
use polaroid_iced::{field, hear};

use super::{Result, simulator};

/// What the field and what listens around it tell in this test.
#[derive(Clone, Debug, PartialEq)]
enum Message {
    Typed(String),
    Heard(Status, bool),
}

#[test]
fn what_listens_around_a_widget_hears_every_event_after_the_widget_and_whether_a_key_was_pressed_while_something_in_it_had_the_focus()
-> Result {
    let typed = field("n", "x", Tone::Given).on_input(Message::Typed);
    let heard = hear(row![typed], |event, status, is_typing| {
        matches!(event, Event::Keyboard(KeyPressed { .. }))
            .then_some(Message::Heard(status, is_typing))
    });
    let mut simulator = simulator(heard);
    simulator.typewrite("a");
    simulator.click("x")?;
    simulator.typewrite("b");
    // the field lets the focus go at Escape, and does not take the key
    simulator.tap_key(Named::Escape);
    let told: Vec<Message> = simulator
        .into_messages()
        .filter(|message| matches!(message, Message::Heard(..)))
        .collect();
    assert_eq!(
        told,
        [
            Message::Heard(Status::Ignored, false),
            Message::Heard(Status::Captured, true),
            Message::Heard(Status::Ignored, true),
        ]
    );
    Ok(())
}
