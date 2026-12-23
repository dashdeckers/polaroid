//! What the tests of a window share: a simulator set as polaroid's is, its pictures, its events.

use std::error::Error;
use std::fs::{self, File};
use std::io::BufReader;
use std::path::Path;

use iced::advanced::widget::Operation;
use iced::advanced::widget::operation::{Outcome, black_box};
use iced::keyboard::{self, Key, Modifiers};
use iced::time::Instant;
use iced::{Color, Event, Point, Size, Theme, Widget, mouse, window};
use iced_test::selector::is_focused;
use iced_test::simulator::press_key;
use iced_test::{Selector, Simulator};

/// What a test returns, so that it can use `?`.
pub type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// The size of the window a test draws in.
pub const WINDOW: Size = Size::new(800.0, 600.0);

/// Returns a simulator of `view` in a window set as polaroid's is.
pub fn simulator<'a, Message: 'a>(view: impl Widget<Message> + 'a) -> Simulator<'a, Message> {
    Simulator::with_size(polaroid_iced::theme::settings(), WINDOW, view)
}

/// What a simulator drew: its pixels, two to a point of the window.
pub struct Shot {
    width: usize,
    rgba: Vec<u8>,
}

impl Shot {
    /// Returns the colour drawn at a point of the window.
    pub fn at(
        &self,
        x: f32,
        y: f32,
    ) -> Color {
        let at = 4 * ((2.0 * y) as usize * self.width + (2.0 * x) as usize);
        let [r, g, b] = [0, 1, 2].map(|channel| self.rgba[at + channel]);
        Color::from_rgb8(r, g, b)
    }
}

/// Returns what `simulator` draws in `theme`, read back from the picture it writes as `name`.
pub fn shot<'a, Message: 'a>(
    simulator: &mut Simulator<'a, Message>,
    theme: &Theme,
    name: &str,
) -> Result<Shot> {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("iced-{name}"));
    let _ = fs::remove_dir_all(&folder);
    simulator
        .snapshot(theme)?
        .matches_image(folder.join("shot.png"))?;
    // the picture is named after the renderer that drew it
    let file = fs::read_dir(&folder)?
        .next()
        .ok_or("no picture was written")??
        .path();
    let mut reader = png::Decoder::new(BufReader::new(File::open(file)?)).read_info()?;
    let size = reader
        .output_buffer_size()
        .ok_or("the picture is too large")?;
    let mut rgba = vec![0; size];
    let width = reader
        .next_frame(&mut rgba)?
        .width as usize;
    Ok(Shot { width, rgba })
}

/// Returns whether two colours are the same to the eye, whatever a renderer rounded.
pub fn is_alike(
    one: Color,
    other: Color,
) -> bool {
    let apart = |a: f32, b: f32| (a - b).abs();
    apart(one.r, other.r) + apart(one.g, other.g) + apart(one.b, other.b) < 0.02
}

/// Returns how many of the widgets `simulator` shows have the focus.
pub fn focused<'a, Message: 'a>(simulator: &mut Simulator<'a, Message>) -> usize {
    let mut all = is_focused().find_all();
    simulator.operate(&mut black_box(&mut all));
    match all.finish() {
        Outcome::Some(found) => found.len(),
        _ => 0,
    }
}

/// Returns the press of `key` while the keys `held` are down.
pub fn pressed(
    key: impl Into<Key>,
    held: Modifiers,
) -> Event {
    let mut press = press_key(key, None);
    if let Event::Keyboard(keyboard::Event::KeyPressed { modifiers, .. }) = &mut press {
        *modifiers = held;
    }
    press
}

/// Returns the press of the keys of a step back.
pub fn step_back() -> Event {
    pressed(Key::Character("z".into()), Modifiers::COMMAND)
}

/// Returns the time a test starts counting from.
#[expect(
    clippy::disallowed_methods,
    reason = "a test makes the times it hands a widget"
)]
pub fn now() -> Instant {
    Instant::now()
}

/// Presses the left button at `from`, moves it over each of `to`, and lets it go if told to.
pub fn drag<'a, Message: 'a>(
    simulator: &mut Simulator<'a, Message>,
    from: (f32, f32),
    to: &[(f32, f32)],
    is_let_go: bool,
) {
    simulator.point_at(Point::from(from));
    simulator.simulate([left(true)]);
    for &to in to {
        moved(simulator, to);
    }
    if is_let_go {
        simulator.simulate([left(false)]);
    }
}

/// Moves the cursor to `to`.
pub fn moved<'a, Message: 'a>(
    simulator: &mut Simulator<'a, Message>,
    to: (f32, f32),
) {
    let position = Point::from(to);
    simulator.point_at(position);
    simulator.simulate([Event::Mouse(
        mouse::Event::CursorMoved { position },
    )]);
}

/// Returns the event of the left button pressed, or let go.
pub fn left(is_pressed: bool) -> Event {
    Event::Mouse(match is_pressed {
        true => mouse::Event::ButtonPressed(mouse::Button::Left),
        false => mouse::Event::ButtonReleased(mouse::Button::Left),
    })
}

/// Returns the event of a frame drawn at `at`.
pub fn frame(at: Instant) -> Event {
    Event::Window(window::Event::RedrawRequested(at))
}
