//! What a drag up or down adjusts: a drag steps, and a press alone is left to what it holds.

use std::time::Duration;

use iced::widget::{button, container, text};
use iced::{Event, Point, Widget, mouse};
use iced_test::Simulator;
use polaroid_iced::scrub;

use super::{frame, left, now, simulator};

/// How high a press goes down: on what is dragged, with room over and under it.
const PRESS: f32 = 110.0;

/// Long enough between frames for any drag to be a slow one.
const SLOWLY: Duration = Duration::from_secs(1);

/// Returns `content` to drag up or down, which tells the steps of a drag.
fn scene<'a>(content: impl Widget<i32> + 'a) -> Simulator<'a, i32> {
    simulator(container(scrub(content).on_scrub(|steps| steps)).padding(100))
}

/// Moves the cursor to this height over what is dragged, as a cursor is moved before it presses.
fn move_to(
    simulator: &mut Simulator<'_, i32>,
    y: f32,
) {
    let position = Point::new(PRESS, y);
    simulator.point_at(position);
    simulator.simulate([Event::Mouse(
        mouse::Event::CursorMoved { position },
    )]);
}

/// Returns what is told when a press is dragged to these heights in turn and let go.
///
/// A frame comes when it is pressed, and `apart` after each height it is dragged to.
fn dragged(
    mut simulator: Simulator<'_, i32>,
    to: &[f32],
    apart: Duration,
) -> Vec<i32> {
    let start = now();
    move_to(&mut simulator, PRESS);
    simulator.simulate([left(true), frame(start)]);
    for (nth, y) in (1..).zip(to) {
        move_to(&mut simulator, *y);
        simulator.simulate([frame(start + apart * nth)]);
    }
    simulator.simulate([left(false)]);
    simulator
        .into_messages()
        .collect()
}

#[test]
fn a_slow_drag_up_tells_a_step_every_few_pixels_and_one_down_takes_them_back() {
    // three whole steps of six pixels, then one more, then five back
    let told = dragged(scene(text("wait")), &[90.0, 85.0, 116.0], SLOWLY);
    assert_eq!(told, [3, 1, -5]);
}

#[test]
fn a_faster_drag_tells_more_steps_of_the_same_pixels() {
    let fast = |to: &[f32], millis| dragged(scene(text("wait")), to, Duration::from_millis(millis));
    // sixty pixels are ten steps at 200 pixels a second and below
    assert_eq!(fast(&[50.0], 300), [10]);
    // at three times that they are some five times as many
    assert_eq!(fast(&[50.0], 100), [51]);
    // and never more than forty times
    assert_eq!(fast(&[50.0], 10), [400]);
    assert_eq!(fast(&[50.0], 1), [400]);
    // back as forth
    assert_eq!(fast(&[50.0, 110.0], 100), [51, -51]);
}

#[test]
fn a_drag_tells_once_a_frame_however_often_it_is_moved() {
    let mut simulator = scene(text("wait"));
    move_to(&mut simulator, PRESS);
    simulator.simulate([left(true)]);
    for y in [104.0, 98.0, 90.0] {
        move_to(&mut simulator, y);
    }
    let start = now();
    // a frame that is drawn again tells nothing again
    simulator.simulate([frame(start), frame(start)]);
    let told: Vec<i32> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [3]);
}

#[test]
fn a_press_that_hardly_moves_is_left_to_what_it_holds() {
    let pressed = || scene(button("wait").on_press(0));
    assert_eq!(dragged(pressed(), &[108.0, 111.0], SLOWLY), [0]);
    assert_eq!(dragged(pressed(), &[], SLOWLY), [0]);
}
