//! The signs: small round buttons that are drawn, and filled while what they stand for is on.

use iced::Widget;
use iced::widget::{column, row};
use polaroid_iced::theme::{LIGHT, control, light, line, size};
use polaroid_iced::{Sign, grip, signed};

use super::{Result, drag, is_alike, shot, simulator};

/// The signs, in the order a picture shows them.
const SIGNS: [Sign; 6] = [
    Sign::Table,
    Sign::Square,
    Sign::Left,
    Sign::Down,
    Sign::Branch,
    Sign::Cross,
];

#[test]
fn a_sign_is_a_small_round_button_that_tells_its_message_when_it_is_pressed() {
    let signs = SIGNS
        .iter()
        .map(|&sign| {
            signed(sign, false)
                .on_press(sign)
                .boxed()
        });
    let mut simulator = simulator(row(signs));
    for nth in [0.5, 1.5, 2.5, 3.5, 4.5, 5.5] {
        drag(
            &mut simulator,
            (nth * control::S, control::S / 2.0),
            &[],
            true,
        );
    }
    let told: Vec<Sign> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, SIGNS);
}

#[test]
fn a_sign_is_filled_with_the_primary_colour_while_it_is_on_and_a_cross_is_never() -> Result {
    let line = |is_on: bool| {
        let signs = SIGNS
            .iter()
            .map(move |&sign| {
                signed(sign, is_on)
                    .on_press(sign)
                    .boxed()
            });
        row(signs)
    };
    let mut simulator = simulator(column![line(false), line(true)]);
    let shot = shot(&mut simulator, &light(), "signs")?;
    // a point inside the rim of the button, left of what it shows
    let rim = |nth: f32, line: f32| shot.at(nth * control::S + 3.0, (line + 0.5) * control::S);
    let primary = LIGHT.primary.color;
    for nth in [0.0, 1.0, 2.0, 3.0, 4.0] {
        assert!(!is_alike(rim(nth, 0.0), primary));
        assert!(is_alike(rim(nth, 1.0), primary));
    }
    assert!(!is_alike(rim(5.0, 1.0), primary));
    Ok(())
}

#[test]
fn the_grip_of_a_line_of_code_is_no_wider_than_its_dots_and_as_tall_as_the_line() {
    let (width, height) = (control::GRIP.width, line(size::TEXT));
    let mut simulator = simulator(grip().on_press(Sign::Grip));
    // a press in its last corner is on it, and one past either side of that is not
    for at in [
        (width - 1.0, height - 1.0),
        (width + 1.0, 1.0),
        (1.0, height + 1.0),
    ] {
        drag(&mut simulator, at, &[], true);
    }
    let told: Vec<Sign> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Sign::Grip]);
}
