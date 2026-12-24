//! A slider told another pointer than its own: the interface is asked which one it shows where.

use iced::mouse::{Cursor, Interaction};
use iced::widget::slider;
use iced::{Point, Renderer, Size, window};
use iced_test::core::renderer::{Headless, Settings};
use iced_test::core::shell::{Bus, Waker};
use iced_test::futures::futures::executor::block_on;
use iced_test::runtime::user_interface::{Cache, State, UserInterface};
use polaroid_iced::pointing;

use super::Result;

#[test]
fn a_slider_told_another_pointer_shows_it_under_the_cursor_and_none_beside_it() -> Result {
    let mut renderer = block_on(<Renderer as Headless>::new(
        Settings::default(),
        Some("vello-cpu"),
    ))
    .ok_or("iced has no renderer in software")?;
    let told = pointing(slider(0..=9_u32, 3, |_| ()), Interaction::Pointer);
    let size = Size::new(100.0, 100.0);
    let mut window = UserInterface::build(told, size, Cache::default(), &mut renderer);
    // the slider lies along the upper edge of the window
    for (y, expected) in [
        (8.0, Interaction::Pointer),
        (80.0, Interaction::None),
    ] {
        let cursor = Cursor::Available(Point::new(50.0, y));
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
