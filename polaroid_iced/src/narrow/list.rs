//! The list of a pick of code: a raised sheet of lines under its pick, the marked one lit.

use iced::advanced::text::{self, Alignment, Renderer as _};
use iced::advanced::{Overlay, Renderer as _, Shell, Text, mouse, renderer, widget};
use iced::alignment::Vertical;
use iced::mouse::ScrollDelta;
use iced::{Event, Point, Rectangle, Renderer, Size, Theme, border};

use super::{Narrow, State};
use crate::theme::field::CODE;
use crate::theme::menu::{self, EDGE};
use crate::theme::{LINE_HEIGHT, font, line, radius, size, stroke};
use crate::unseen::unseen;

/// How many lines of a list show at most, and how tall one is: as its pick.
pub(super) const LINES: usize = 8;
pub(super) const LINE: f32 = line(size::TEXT) + CODE.top + CODE.bottom;
/// The room at the right of a list for the bar that says where its lines are of all it has.
pub(super) const BAR: f32 = 10.0;

/// The list of a pick: where it lies in its window, and how many of its lines show.
pub(super) struct List<'a, T: Clone, Message> {
    pub pick: &'a Narrow<'a, T, Message>,
    pub state: &'a mut State<T>,
    pub bounds: Rectangle,
    pub shown: usize,
    pub window: Size,
}

/// Returns how tall a list of `lines` is.
pub(super) fn tall(lines: usize) -> f32 {
    lines as f32 * LINE + 2.0 * EDGE
}

/// Returns where the line lies that shows as the `nth` of a list at `bounds`.
fn shown(
    bounds: Rectangle,
    nth: usize,
) -> Rectangle {
    Rectangle {
        x: bounds.x + stroke::THIN,
        y: bounds.y + EDGE + nth as f32 * LINE,
        width: bounds.width - 2.0 * stroke::THIN,
        height: LINE,
    }
}

impl<T: Clone, Message> Overlay<Message, Theme, Renderer> for List<'_, T, Message> {
    fn operate(
        &mut self,
        _renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        let lines = self
            .state
            .lines
            .iter_mut()
            .skip(self.state.first)
            .take(self.shown);
        for (nth, written) in lines.enumerate() {
            operation.text(None, shown(self.bounds, nth), written);
        }
    }

    fn update(
        &mut self,
        event: &Event,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(over) = cursor.position_over(self.bounds) else {
            return;
        };
        let turned = match event {
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => match delta {
                ScrollDelta::Lines { y, .. } => *y,
                ScrollDelta::Pixels { y, .. } => y / LINE,
            },
            Event::Mouse(
                mouse::Event::CursorMoved { .. } | mouse::Event::ButtonPressed(mouse::Button::Left),
            ) => 0.0,
            _ => return,
        };
        let state = &mut *self.state;
        // the wheel moves it by a line at the least, and the line under the cursor is marked
        let last = state.lines.len() - self.shown;
        let moved = turned
            .abs()
            .ceil()
            .copysign(turned);
        state.first = (state.first as f32 - moved).clamp(0.0, last as f32) as usize;
        let line = ((over.y - self.bounds.y - EDGE) / LINE).clamp(0.0, (self.shown - 1) as f32);
        state.marked = state.first + line as usize;
        if let Event::Mouse(mouse::Event::ButtonPressed(_)) = event {
            self.pick
                .take(state, shell);
        }
        shell.capture_event();
        shell.request_redraw();
    }

    fn mouse_interaction(
        &self,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        match cursor.is_over(self.bounds) {
            true => mouse::Interaction::Pointer,
            false => mouse::Interaction::None,
        }
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        _cursor: mouse::Cursor,
    ) {
        let State {
            lines,
            marked,
            first,
            ..
        } = &*self.state;
        let (bounds, style) = (self.bounds, menu::list(theme));
        // over all the window has, and its shadow about it
        renderer.with_layer(Rectangle::with_size(self.window), |renderer| {
            let sheet = renderer::Quad {
                bounds,
                border: style.border,
                shadow: style.shadow,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(sheet, style.background);
            let showing: Vec<_> = lines
                .iter()
                .enumerate()
                .skip(*first)
                .take(self.shown)
                .collect();
            for &(nth, written) in &showing {
                let line = shown(bounds, nth - first);
                let ink = match nth == *marked {
                    true => style.on_lit,
                    false => style.text,
                };
                if nth == *marked {
                    let mark = renderer::Quad {
                        bounds: line,
                        border: style.mark,
                        ..renderer::Quad::default()
                    };
                    renderer.fill_quad(mark, style.lit);
                }
                let text = Text {
                    content: written.clone(),
                    bounds: line.size(),
                    size: size::TEXT.into(),
                    line_height: LINE_HEIGHT,
                    font: font::MONO,
                    align_x: Alignment::Left,
                    align_y: Vertical::Center,
                    shaping: text::Shaping::default(),
                    wrapping: text::Wrapping::None,
                    ellipsis: text::Ellipsis::None,
                    hint_factor: None,
                };
                // what a line reads stands under what its pick reads
                let at = Point::new(bounds.x + EDGE + CODE.left, line.center_y());
                renderer.fill_text(text, at, ink, line);
            }
            let over = renderer::Quad {
                bounds,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(over, unseen(showing));
            if self.shown < lines.len() {
                let part =
                    |of: usize| (bounds.height - 2.0 * EDGE) * of as f32 / lines.len() as f32;
                let bar = renderer::Quad {
                    bounds: Rectangle {
                        x: bounds.x + bounds.width - (BAR + stroke::MEDIUM) / 2.0,
                        y: bounds.y + EDGE + part(*first),
                        width: stroke::MEDIUM,
                        height: part(self.shown),
                    },
                    border: border::rounded(radius::FULL),
                    ..renderer::Quad::default()
                };
                renderer.fill_quad(bar, style.aside);
            }
        });
    }
}
