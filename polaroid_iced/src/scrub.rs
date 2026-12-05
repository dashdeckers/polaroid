//! What a drag up or down adjusts, as a slider is dragged; a press alone is left to what it holds.
//!
//! A slow drag steps evenly, to set a value exactly; a faster one steps more to the pixel.

mod widget;

use iced::time::Instant;
use iced::{Element, Renderer, Theme, Widget};

/// How far a slow drag goes for a step, and the pixels a second up to which a drag is slow.
const STEP: f32 = 6.0;
const SLOW: f32 = 200.0;
/// How steeply a drag steps more as it gets faster than that, and the most it ever does.
const POWER: f32 = 1.5;
const MOST: f32 = 40.0;

/// Returns `content`, which nothing adjusts until it is told what a drag tells.
pub fn scrub<'a, Message>(
    content: impl Widget<Message, Theme, Renderer> + 'a
) -> Scrub<'a, Message> {
    Scrub {
        content: [content._boxed()],
        on_scrub: None,
    }
}

/// What is shown, and what a drag up or down from it tells.
pub struct Scrub<'a, Message> {
    content: [Element<'a, Message>; 1],
    on_scrub: Option<Box<dyn Fn(i32) -> Message + 'a>>,
}

impl<'a, Message> Scrub<'a, Message> {
    /// Sets what a drag tells, once a frame: the steps it went further up, or down if under none.
    pub fn on_scrub(
        mut self,
        on_scrub: impl Fn(i32) -> Message + 'a,
    ) -> Self {
        self.on_scrub = Some(Box::new(on_scrub));
        self
    }
}

/// What a press on it is doing.
#[derive(Default)]
struct State {
    is_pressed: bool,
    /// How high the press was, or its drag at the latest frame.
    from: Option<f32>,
    /// How high the cursor was last seen, in the window as every move tells it.
    high: Option<f32>,
    is_dragged: bool,
    /// The part of a step that is not told yet.
    carried: f32,
    /// When the latest frame was, from which the speed of the drag is told.
    frame: Option<Instant>,
}

impl State {
    /// Returns the whole steps a drag went since the frame before `now`, and keeps the rest.
    fn steps(
        &mut self,
        now: Instant,
    ) -> i32 {
        let since = self
            .frame
            .replace(now)
            .map(|frame| (now - frame).as_secs_f32());
        let (true, Some(from), Some(high)) = (self.is_dragged, self.from, self.high) else {
            return 0;
        };
        self.from = Some(high);
        // the first frame of a drag tells no speed, and steps as a slow one
        let speed = since
            .filter(|since| *since > 0.0)
            .map_or(0.0, |since| (high - from).abs() / since);
        let gain = (speed / SLOW)
            .max(1.0)
            .powf(POWER)
            .min(MOST);
        self.carried += (high - from) / STEP * gain;
        let steps = self.carried.trunc();
        self.carried -= steps;
        steps as i32
    }
}
