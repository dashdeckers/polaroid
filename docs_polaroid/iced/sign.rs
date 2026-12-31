//! The signs: small round buttons that are drawn, and filled while what they stand for is on.

use iced::widget::{column, container, row};
use iced::{Color, Padding, Widget};
use polaroid_iced::theme::{LIGHT, control, light, line, size};
use polaroid_iced::{Sign, grip, offered, signed};

use super::{Result, drag, is_alike, shot, simulator};

/// The signs, in the order a picture shows them.
const SIGNS: [Sign; 5] = [
    Sign::Table,
    Sign::Square,
    Sign::Left,
    Sign::Down,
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
    for nth in [0.5, 1.5, 2.5, 3.5, 4.5] {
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
    for nth in [0.0, 1.0, 2.0, 3.0] {
        assert!(!is_alike(rim(nth, 0.0), primary));
        assert!(is_alike(rim(nth, 1.0), primary));
    }
    assert!(!is_alike(rim(4.0, 1.0), primary));
    Ok(())
}

#[test]
fn a_sign_that_is_offered_tells_its_message_and_is_pale_and_takes_no_press_where_it_has_none()
-> Result {
    let mut simulator = simulator(row![
        offered(Sign::Back, Some(Sign::Back)),
        offered(Sign::Back, None),
        offered(Sign::Forward, Some(Sign::Forward)),
    ]);
    let shot = shot(&mut simulator, &light(), "signs-offered")?;
    // the darkest that is drawn of the sign in the button at `nth`
    let ink = |nth: usize| {
        let points = (0..24).flat_map(|x| (0..24).map(move |y| (x as f32, y as f32)));
        points
            .map(|(x, y)| {
                let left = nth as f32 * control::S;
                shot.at(left + x, (control::M - 24.0) / 2.0 + y)
                    .relative_luminance()
            })
            .fold(1.0, f32::min)
    };
    assert!(ink(0) < 0.5 * ink(1));
    for nth in [0.5, 1.5, 2.5] {
        drag(
            &mut simulator,
            (nth * control::S, control::M / 2.0),
            &[],
            true,
        );
    }
    let told: Vec<Sign> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Sign::Back, Sign::Forward]);
    Ok(())
}

#[test]
fn a_sign_is_drawn_from_a_whole_pixel_wherever_its_button_lies() -> Result {
    // the drawing, 15 by 11 in a button of 24, starts on a whole pixel only where both are set in
    let drawn = |off: f32, name: &str| -> Result<Vec<Color>> {
        let sign = signed(Sign::Table, false).on_press(());
        let padding = Padding::default()
            .left(off)
            .top(off);
        let mut simulator = simulator(container(sign).padding(padding));
        let shot = shot(&mut simulator, &light(), name)?;
        // two pixels to a point
        let pixels = (0..22).flat_map(|y| (0..30).map(move |x| (x as f32, y as f32)));
        Ok(pixels
            .map(|(x, y)| shot.at(5.0 + x / 2.0, 7.0 + y / 2.0))
            .collect())
    };
    let whole = drawn(0.5, "sign-whole")?;
    let half = drawn(0.0, "sign-half")?;
    // it is drawn at all, and the same in both
    assert!(
        whole
            .iter()
            .any(|&color| !is_alike(color, whole[4 * 30 + 4]))
    );
    assert_eq!(whole, half);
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
