//! A switch of stops along a pill: its thumb slides to the chosen stop, glows, and may be a button.

mod draw;
mod update;
mod widget;

use iced::time::Instant;
use iced::{Animation, Element, Rectangle, Renderer, Theme, Widget, mouse};

use crate::theme::{Role, Scheme, spacing};

/// How far the thumb lies inside the track.
const INSET: f32 = spacing::XS;

/// Returns a switch whose thumb is at the stop of this index, and which has no stops yet.
pub fn switch<'a, Message>(chosen: usize) -> Switch<'a, Message> {
    Switch {
        chosen,
        contents: Vec::new(),
        stops: Vec::new(),
    }
}

/// Stops side by side in a track, each as wide as the widest, and a thumb at the chosen one.
pub struct Switch<'a, Message> {
    chosen: usize,
    /// What each stop shows, which is drawn in the colour of the thumb where the thumb is.
    contents: Vec<Element<'a, Message>>,
    stops: Vec<Stop<Message>>,
}

/// What a stop tells when it is chosen, and when pressed once it is, and the role of its colours.
struct Stop<Message> {
    on_choose: Message,
    on_press: Option<Message>,
    role: fn(&Scheme) -> Role,
}

/// Where the thumb is shown, and what a press on the switch is doing.
struct State {
    /// The index of the stop that the thumb slides to, from where it was.
    slide: Animation<f32>,
    /// When the latest frame was, at which the slide is drawn.
    now: Option<Instant>,
    /// The stop a press went down on, and where across.
    pressed: Option<(usize, f32)>,
    /// How far the thumb is dragged from its stop.
    dragged: Option<f32>,
    /// The stop that was under the cursor when it last moved.
    lit: Option<usize>,
}

impl<'a, Message> Switch<'a, Message> {
    /// Adds a stop that shows `content`, tells `on_choose` when pressed, and glows in `role`.
    pub fn stop(
        self,
        content: impl Widget<Message, Theme, Renderer> + 'a,
        on_choose: Message,
        role: fn(&Scheme) -> Role,
    ) -> Self {
        self.push(content, on_choose, None, role)
    }

    /// Adds a stop as [`Self::stop`] whose thumb, once there, is a button that tells `on_press`.
    pub fn button(
        self,
        content: impl Widget<Message, Theme, Renderer> + 'a,
        on_choose: Message,
        on_press: Message,
        role: fn(&Scheme) -> Role,
    ) -> Self {
        self.push(content, on_choose, Some(on_press), role)
    }

    /// Adds a stop, whose thumb is a button if there is something for a press on it to tell.
    fn push(
        mut self,
        content: impl Widget<Message, Theme, Renderer> + 'a,
        on_choose: Message,
        on_press: Option<Message>,
        role: fn(&Scheme) -> Role,
    ) -> Self {
        self.contents
            .push(content._boxed());
        self.stops
            .push(Stop {
                on_choose,
                on_press,
                role,
            });
        self
    }

    /// Returns the room of the stop at `at`, which may lie between two as the thumb slides.
    fn cell(
        &self,
        bounds: Rectangle,
        at: f32,
    ) -> Rectangle {
        let width = (bounds.width - 2.0 * INSET) / self.stops.len() as f32;
        Rectangle {
            x: bounds.x + INSET + at * width,
            y: bounds.y + INSET,
            width,
            height: bounds.height - 2.0 * INSET,
        }
    }

    /// Returns the index of the last stop, as far as a thumb goes.
    fn last(&self) -> f32 {
        self.stops
            .len()
            .saturating_sub(1) as f32
    }

    /// Returns the stop under `cursor`, if it is over the switch.
    fn stop_under(
        &self,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<usize> {
        let point = cursor.position_over(bounds)?;
        let width = self
            .cell(bounds, 0.0)
            .width;
        let at = (point.x - bounds.x - INSET) / width;
        Some(at.clamp(0.0, self.last()) as usize).filter(|stop| *stop < self.stops.len())
    }

    /// Returns where the thumb is shown: at a stop, or between two as it slides or is dragged.
    fn at(
        &self,
        state: &State,
        bounds: Rectangle,
    ) -> f32 {
        let width = self
            .cell(bounds, 0.0)
            .width;
        match (state.dragged, state.now) {
            (Some(moved), _) => (self.chosen as f32 + moved / width).clamp(0.0, self.last()),
            (None, Some(now)) => state
                .slide
                .interpolate(now),
            (None, None) => state.slide.value(),
        }
    }
}
