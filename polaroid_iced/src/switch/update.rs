//! What a frame, a press and a drag do to a switch.

use iced::advanced::Shell;
use iced::{Animation, Event, Rectangle, mouse, window};

use super::{State, Switch};
use crate::theme::{DRAG, motion};

impl<Message: Clone> Switch<'_, Message> {
    /// Takes in `event`: slides the thumb, has it follow a drag, and tells what a press asks.
    pub(super) fn react(
        &self,
        state: &mut State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        let under = self.stop_under(bounds, cursor);
        let chosen = self.chosen as f32;
        match event {
            Event::Window(window::Event::RedrawRequested(now)) => {
                state.now = Some(*now);
                if state.slide.value() != chosen {
                    state
                        .slide
                        .go_mut(chosen, *now);
                }
                if state
                    .slide
                    .is_animating(*now)
                {
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let (Some(stop), Some(point)) = (under, cursor.position()) {
                    state.pressed = Some((stop, point.x));
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                // the thumb follows a press on it across, unless what a stop shows took the drag
                if let Some((stop, from)) = state.pressed
                    && stop == self.chosen
                    && !shell.is_event_captured()
                {
                    let moved = position.x - from;
                    if state
                        .dragged
                        .is_some()
                        || moved.abs() >= DRAG
                    {
                        state.dragged = Some(moved);
                        shell.capture_event();
                        shell.request_redraw();
                    }
                }
                if state.lit != under {
                    state.lit = under;
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                shell.request_redraw();
                if let Some(told) = self.released(state, bounds, under) {
                    shell.publish(told);
                }
            }
            _ => {}
        }
    }

    /// Ends a press with the cursor over the stop `under`, and returns what that tells.
    fn released(
        &self,
        state: &mut State,
        bounds: Rectangle,
        under: Option<usize>,
    ) -> Option<Message> {
        let (pressed, _) = state
            .pressed
            .take()?;
        let on_choose = |stop: usize| {
            let stop = self
                .stops
                .get(stop)?;
            Some(
                stop.on_choose
                    .clone(),
            )
        };
        // a dragged thumb goes to the stop nearest where it was let go, and slides there
        if let Some(moved) = state.dragged.take() {
            let width = self
                .cell(bounds, 0.0)
                .width;
            let dropped = (self.chosen as f32 + moved / width).clamp(0.0, self.last());
            state.slide = Animation::new(dropped).duration(motion::SHORT);
            let stop = dropped.round() as usize;
            return on_choose(stop).filter(|_| stop != self.chosen);
        }
        if under != Some(pressed) {
            return None;
        }
        match pressed == self.chosen {
            true => self
                .stops
                .get(pressed)?
                .on_press
                .clone(),
            false => on_choose(pressed),
        }
    }
}
