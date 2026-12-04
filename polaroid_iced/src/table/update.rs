//! What a table makes of an event: the wheel scrolls it, a drag selects cells, Ctrl+C copies.

use iced::keyboard::{self, Key};
use iced::widget::canvas::{Action, Event};
use iced::{Point, Rectangle, mouse};

use super::{Asked, Table, View};
use crate::theme::table::{COLUMN, NOTCH, ROW};

impl Table<'_> {
    /// Scrolls or selects as `event` has it, and returns what that asks of the canvas.
    pub(super) fn react(
        &self,
        view: &mut View,
        event: &Event,
        bounds: Rectangle,
        body: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Asked>> {
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                view.modifiers = *modifiers;
                None
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if view.is_active && modifiers.command() && key.as_ref() == Key::Character("c") =>
            {
                let (rows, columns) = view.span()?;
                Some(Action::publish(Asked::Copy { rows, columns }).and_capture())
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                // a press elsewhere, as in a text field, takes Ctrl+C from the table
                view.is_active = cursor.is_over(bounds);
                let at = self.cell_at(view, body, cursor.position_in(bounds)?);
                view.selection = at.map(|at| (at, at));
                view.is_selecting = true;
                let action = match at {
                    Some((row, _)) => Action::publish(Asked::Row(row)),
                    None => Action::request_redraw(),
                };
                Some(action.and_capture())
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) if view.is_selecting => {
                let point = *position - (bounds.position() - Point::ORIGIN);
                let at = self.cell_at(view, body, point)?;
                if let Some((_, end)) = &mut view.selection {
                    *end = at;
                }
                Some(Action::request_redraw())
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                view.is_selecting = false;
                None
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) if cursor.is_over(bounds) => {
                let (x, y) = match *delta {
                    mouse::ScrollDelta::Lines { x, y } => (x * NOTCH, y * NOTCH),
                    mouse::ScrollDelta::Pixels { x, y } => (x, y),
                };
                let (x, y) = match view
                    .modifiers
                    .shift()
                {
                    true => (y, 0.0),
                    false => (x, y),
                };
                let shown = (body.height / ROW).floor() as f64;
                // less a row at the least, so that the last one stays in view
                let last = (self.count() as f64 - shown.max(1.0)).max(0.0);
                let right = (self.columns.len() as f32 * COLUMN - body.width).max(0.0);
                // a table that is all in view leaves the wheel to what it lies on
                if last == 0.0 && right == 0.0 {
                    return None;
                }
                view.row = (view.row - (y / ROW) as f64).clamp(0.0, last);
                view.x = (view.x - x).clamp(0.0, right);
                Some(Action::request_redraw().and_capture())
            }
            _ => None,
        }
    }

    /// Returns the rows in view to ask for, if it holds not all of them and has not asked yet.
    pub(super) fn lacks(
        &self,
        view: &mut View,
        body: Rectangle,
    ) -> Option<Asked> {
        let held = &self
            .rows
            .as_ref()?
            .held;
        let (seen, _) = self.seen(view, body);
        if seen.is_empty() || held.start <= seen.start && seen.end <= held.end {
            view.asked = 0..0;
            return None;
        }
        (view.asked != seen).then(|| {
            view.asked = seen.clone();
            Asked::Rows(seen)
        })
    }
}
