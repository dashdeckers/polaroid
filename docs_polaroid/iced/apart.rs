//! Layers under a simulator: a field under one hears of a press that another field took.

use iced::Fill;
use iced::widget::{column, container, space, stack};
use polaroid_iced::theme::field::Tone;
use polaroid_iced::{apart, field};

use super::{Result, focused, simulator};

#[test]
fn a_field_under_a_layer_gives_up_the_focus_at_a_press_that_another_field_took() -> Result {
    let above = field::<()>("above", "", Tone::Given).on_input(|_| ());
    let under = field("under", "", Tone::Given).on_input(|_| ());
    let layer = container(space())
        .width(Fill)
        .height(Fill);
    let mut simulator = simulator(column![
        above,
        apart(stack![under, layer])
    ]);
    simulator.click("under")?;
    // the field above takes the press, and iced's stack alone would hand it to its layer only
    simulator.click("above")?;
    assert_eq!(focused(&mut simulator), 1);
    Ok(())
}
