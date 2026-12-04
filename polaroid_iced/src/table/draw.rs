//! How a table is drawn: its header, the numbers of its rows, and the cells in view.

use iced::alignment::Vertical;
use iced::widget::canvas::{self, Frame, Geometry};
use iced::widget::text;
use iced::{Color, Point, Rectangle, Renderer, Size, Theme};

use super::{Table, View};
use crate::theme::table::{COLUMN, HEADER, PAD, ROW, TEXT};
use crate::theme::{Scheme, font, opacity, stroke};

impl Table<'_> {
    /// Draws the header, the numbers of the rows in view and the cells in view that it holds.
    pub(super) fn paint(
        &self,
        view: &View,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Size,
    ) -> Geometry {
        let scheme = Scheme::of(theme);
        let fade = |color: Color| match self.is_dimmed {
            true => color.scale_alpha(opacity::DIMMED),
            false => color,
        };
        let (ink, muted) = (fade(scheme.on_surface), fade(scheme.on_surface_variant));
        let body = self.body(view, bounds);
        let (rows, columns) = self.seen(view, body);
        // where a row and a column start on the canvas
        let first = rows.start;
        let down = |row: usize| body.y + (row - first) as f32 * ROW;
        let along = |column: usize| body.x - view.x + column as f32 * COLUMN;

        // on whatever it lies on, as a card
        let mut frame = Frame::new(renderer, bounds);
        for row in rows
            .clone()
            .filter(|row| row % 2 == 1)
        {
            let stripe = Size::new(bounds.width, ROW);
            frame.fill_rectangle(
                Point::new(0.0, down(row)),
                stripe,
                ink.scale_alpha(opacity::STRIPE),
            );
        }
        let rule = Size::new(bounds.width, stroke::THIN);
        frame.fill_rectangle(
            Point::new(0.0, HEADER - stroke::THIN),
            rule,
            fade(scheme.outline_variant),
        );

        // the numbers of the rows stay put, left of whatever is scrolled to
        for row in rows.clone() {
            frame.fill_text(line(
                &(row + 1).to_string(),
                0.0,
                down(row),
                body.x,
                true,
                muted,
            ));
        }
        // the names and kinds of the columns scroll along with their cells
        let header = Rectangle::new(Point::new(body.x, 0.0), Size::new(body.width, HEADER));
        let headed = columns.clone().zip(
            self.columns
                .get(columns.clone())
                .unwrap_or_default(),
        );
        frame.with_clip(header, |frame| {
            for (index, column) in headed.clone() {
                let (x, numeric) = (along(index), column.is_numeric);
                frame.fill_text(canvas::Text {
                    font: font::BOLD,
                    ..line(column.name, x, 0.0, COLUMN, numeric, ink)
                });
                frame.fill_text(line(column.kind, x, HEADER - ROW, COLUMN, numeric, muted));
            }
        });
        frame.with_clip(body, |frame| {
            if let Some((picked, across)) = view.span() {
                // from the first row in view, as nothing is drawn above the cells
                let top = picked
                    .start
                    .max(first);
                let size = Size::new(
                    across.len() as f32 * COLUMN,
                    picked
                        .end
                        .saturating_sub(top) as f32
                        * ROW,
                );
                let selected = fade(
                    scheme
                        .primary
                        .container,
                );
                frame.fill_rectangle(Point::new(along(across.start), down(top)), size, selected);
            }
            let Some(held) = &self.rows else {
                return;
            };
            for (index, column) in headed {
                for row in rows
                    .clone()
                    .filter(|row| {
                        held.held
                            .contains(row)
                    })
                {
                    let text = (held.cell)(row, index);
                    let at = (along(index), down(row));
                    frame.fill_text(line(&text, at.0, at.1, COLUMN, column.is_numeric, ink));
                }
            }
        });
        frame.into_geometry()
    }
}

/// Returns a line of text in a cell of this `width` at `x` and `y`, numbers to the right.
fn line(
    content: &str,
    x: f32,
    y: f32,
    width: f32,
    numeric: bool,
    color: Color,
) -> canvas::Text {
    let (x, align_x) = match numeric {
        true => (x + width - PAD, text::Alignment::Right),
        false => (x + PAD, text::Alignment::Left),
    };
    canvas::Text {
        // a text of several lines on one, as a row is one line high
        content: content
            .lines()
            .collect::<Vec<_>>()
            .join(" "),
        position: Point::new(x, y + ROW / 2.0),
        color,
        size: TEXT.into(),
        align_x,
        align_y: Vertical::Center,
        max_width: width - 2.0 * PAD,
        wrapping: text::Wrapping::None,
        ellipsis: text::Ellipsis::End,
        font: font::SANS,
        ..canvas::Text::default()
    }
}
