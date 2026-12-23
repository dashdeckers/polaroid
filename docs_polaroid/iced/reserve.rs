//! A reserved key under a simulator: the field that has the focus is not pressed it.

use iced::event::Status;
use iced::keyboard::{Key, Modifiers};
use polaroid_iced::theme::field::Tone;
use polaroid_iced::{field, reserve};

use super::{Result, simulator, step_back};

#[test]
fn a_reserved_key_is_not_pressed_for_the_field_that_has_the_focus() -> Result {
    let is_reserved = |key: &Key, modifiers: Modifiers| {
        modifiers.command() && key.as_ref() == Key::Character("z")
    };
    let typed = field("n", "", Tone::Given).on_input(|text: String| text);
    let mut simulator = simulator(reserve(typed, is_reserved));
    simulator.click("n")?;
    simulator.typewrite("ab");
    // iced's field would take the key and tell a step back of its own
    assert_eq!(simulator.simulate([step_back()]), [Status::Ignored]);
    let told: Vec<String> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, ["a", "ab"]);
    Ok(())
}
