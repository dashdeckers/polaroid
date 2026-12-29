//! What is said of a thing while the cursor rests on it.

use iced::Element;
use polaroid_iced::theme::field::Tone;
use polaroid_iced::{Help, field, leave};

use super::{Result, focused, simulator};

/// Returns the field of an id, of which its sentence is said while help `is_on`.
fn helped(is_on: bool) -> Element<'static, String> {
    let typed = field("id", "sound", Tone::Given).on_input(|typed| typed);
    Help(is_on).of(leave(typed, None), "The id of the node.")
}

#[test]
fn a_field_keeps_the_focus_when_something_comes_to_be_said_of_it() -> Result {
    let mut simulator = simulator(helped(false));
    simulator.click("sound")?;
    assert_eq!(focused(&mut simulator), 1);
    for is_on in [true, false] {
        simulator = simulator.rebuild(helped(is_on));
        assert_eq!(focused(&mut simulator), 1, "with help on: {is_on}");
    }
    Ok(())
}
