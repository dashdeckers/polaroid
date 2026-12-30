//! What a press on a thing tells: at the press, a second one in a row after it, a handle, and the
//! right button.

use iced::mouse::{self, Cursor, Interaction};
use iced::widget::{button, column, container, space, text};
use iced::{Element, Event, Point, Renderer, Size, Widget, window};
use iced_test::core::renderer::{Headless, Settings};
use iced_test::core::shell::{Bus, Waker};
use iced_test::futures::futures::executor::block_on;
use iced_test::runtime::user_interface::{Cache, State, UserInterface};
use polaroid_iced::{handle, pressed, right_pressed};

use super::{Result, left, simulator};

/// What a test is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Told {
    /// The thing was pressed.
    Press,
    /// It was pressed a second time in a row.
    Twice,
    /// A button was pressed and let go.
    Button,
    /// What the thing lies on was pressed.
    Under,
}

/// Returns a face of 100 by 40 at the upper left corner of the window, to press on.
fn face<'a>() -> Element<'a, Told> {
    container(text("face"))
        .width(100)
        .height(40)
        .boxed()
}

#[test]
fn what_is_pressed_tells_at_the_press_and_a_button_when_it_is_let_go() {
    let button = button(text("button")).on_press(Told::Button);
    let mut simulator = simulator(column![
        pressed(face(), Told::Press, None),
        button
    ]);
    simulator.point_at((20.0, 20.0));
    simulator.simulate([left(true)]);
    // the button lies under the face
    simulator.point_at((20.0, 50.0));
    simulator.simulate([left(true)]);
    assert_eq!(
        simulator
            .drain()
            .collect::<Vec<_>>(),
        [Told::Press]
    );
    simulator.simulate([left(false)]);
    assert_eq!(
        simulator
            .drain()
            .collect::<Vec<_>>(),
        [Told::Button]
    );
}

#[test]
fn a_second_press_in_a_row_tells_after_what_each_press_tells() {
    let mut simulator = simulator(pressed(face(), Told::Press, Told::Twice));
    simulator.point_at((20.0, 20.0));
    simulator.simulate([
        left(true),
        left(false),
        left(true),
        left(false),
    ]);
    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(
        told,
        [
            Told::Press,
            Told::Press,
            Told::Twice
        ]
    );
}

#[test]
fn a_press_that_is_told_is_taken_and_what_it_lies_on_hears_nothing_of_it() {
    let inner = pressed(face(), Told::Press, None);
    let mut simulator = simulator(pressed(inner, Told::Under, None));
    simulator.point_at((20.0, 20.0));
    simulator.simulate([left(true), left(false)]);
    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Told::Press]);
}

#[test]
fn a_button_given_a_press_keeps_it_and_a_button_given_none_leaves_it_to_what_is_pressed() {
    let keeps = pressed(
        button(text("keeps")).on_press(Told::Button),
        Told::Press,
        None,
    );
    let leaves = pressed(button(text("leaves")), Told::Press, None);
    let mut simulator = simulator(column![keeps, leaves]);
    simulator.point_at((10.0, 10.0));
    simulator.simulate([left(true), left(false)]);
    // the second button lies under the first
    simulator.point_at((10.0, 40.0));
    simulator.simulate([left(true), left(false)]);
    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Told::Button, Told::Press]);
}

#[test]
fn a_handle_shows_the_hand_that_grabs_while_the_pointer_is_over_it() -> Result {
    let mut renderer = block_on(<Renderer as Headless>::new(
        Settings::default(),
        Some("vello-cpu"),
    ))
    .ok_or("iced has no renderer in software")?;
    let grip = handle(
        container(space())
            .width(40)
            .height(40),
        Told::Press,
        None,
    );
    let size = Size::new(100.0, 100.0);
    let mut window = UserInterface::build(grip, size, Cache::default(), &mut renderer);
    // the handle lies in the upper left corner of the window
    for (at, expected) in [
        (20.0, Interaction::Grab),
        (80.0, Interaction::None),
    ] {
        let cursor = Cursor::Available(Point::new(at, at));
        let (state, _) = window.update(
            &window::Headless,
            &Waker::noop(),
            &[],
            cursor,
            &mut renderer,
            &mut Bus::new(),
        );
        let State::Updated {
            mouse_interaction, ..
        } = state
        else {
            return Err("the window is outdated".into());
        };
        assert_eq!(mouse_interaction, expected);
    }
    Ok(())
}

#[test]
fn a_right_press_is_told_and_taken_and_a_left_one_is_left_to_what_is_held() {
    let held = button(text("button")).on_press(Told::Button);
    let inner = right_pressed(held, Told::Press);
    let mut simulator = simulator(right_pressed(inner, Told::Under));
    simulator.point_at((10.0, 10.0));
    let right = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
    simulator.simulate([right, left(true), left(false)]);
    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Told::Press, Told::Button]);
}
