//! How a table is drawn: its header, the numbers of its rows, and the cells in view.

use std::hash::{DefaultHasher, Hash, Hasher};

use iced::advanced::Renderer as _;
use iced::advanced::renderer::Quad;
use iced::advanced::text::{Alignment, Ellipsis, Renderer as _, Shaping, Text, Wrapping};
use iced::alignment::Vertical;
use iced::{Color, Font, Point, Rectangle, Renderer, Size, Theme};

use super::{Table, View};
use crate::theme::table::{COLUMN, HEADER, PAD, ROW, TEXT};
use crate::theme::{LINE_HEIGHT, Scheme, font, opacity, stroke};
use crate::unseen::unseen;

impl Table<'_> {
    /// Draws in `bounds` the header, the numbers of the rows in view and the cells in view that
    /// it holds.
    pub(super) fn paint(
        &self,
        view: &View,
        renderer: &mut Renderer,
        theme: &Theme,
        bounds: Rectangle,
    ) {
        let scheme = Scheme::of(theme);
        let fade = |color: Color| match self.is_dimmed {
            true => color.scale_alpha(opacity::DIMMED),
            false => color,
        };
        let (ink, muted) = (fade(scheme.on_surface), fade(scheme.on_surface_variant));
        let corner = bounds.position() - Point::ORIGIN;
        let body = self.body(view, bounds.size());
        // as wide as the numbers were measured, which a sum with the corner may not give back
        let numbers = body.x;
        let body = body + corner;
        let (rows, columns) = self.seen(view, body);
        let first = rows.start;
        let down = |row: usize| body.y + (row - first) as f32 * ROW;
        let along = |column: usize| body.x - view.x + column as f32 * COLUMN;
        let cell =
            |x: f32, y: f32, width: f32| Rectangle::new(Point::new(x, y), Size::new(width, ROW));

        for row in rows
            .clone()
            .filter(|row| row % 2 == 1)
        {
            let stripe = cell(bounds.x, down(row), bounds.width);
            fill(renderer, stripe, bounds, ink.scale_alpha(opacity::STRIPE));
        }
        let rule = Rectangle {
            y: body.y - stroke::THIN,
            height: stroke::THIN,
            ..bounds
        };
        fill(renderer, rule, bounds, fade(scheme.outline_variant));
        if let Some((picked, across)) = self.span(view) {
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
            let selected = Rectangle::new(Point::new(along(across.start), down(top)), size);
            let primary = scheme
                .primary
                .container;
            fill(renderer, selected, body, fade(primary));
        }

        // all that the texts of the table say, and where and how they are set
        let mut said = DefaultHasher::new();
        (
            rows.clone(),
            body.x.to_bits(),
            view.x.to_bits(),
            self.is_dimmed,
        )
            .hash(&mut said);
        // the numbers of the rows stay put, left of whatever is scrolled to
        for row in rows.clone() {
            let number = cell(bounds.x, down(row), numbers);
            let (text, at) = line(&row.to_string(), number, true, font::SANS);
            renderer.fill_text(text, at, muted, bounds);
        }
        let header = Rectangle {
            y: bounds.y,
            height: HEADER,
            ..body
        };
        let headed = columns.clone().zip(
            self.columns
                .get(columns.clone())
                .unwrap_or_default(),
        );
        for (index, column) in headed {
            let (x, numeric) = (along(index), column.is_numeric);
            (column.name, column.kind, numeric).hash(&mut said);
            let (name, at) = line(column.name, cell(x, bounds.y, COLUMN), numeric, font::BOLD);
            renderer.fill_text(name, at, ink, header);
            let kind = cell(x, body.y - ROW, COLUMN);
            let (kind, at) = line(column.kind, kind, numeric, font::SANS);
            renderer.fill_text(kind, at, muted, header);
            let Some(held) = &self.rows else {
                continue;
            };
            for row in rows
                .clone()
                .filter(|row| {
                    held.held
                        .contains(row)
                })
            {
                let text = (held.cell)(row, index);
                (row, &text).hash(&mut said);
                let (text, ink) = match &text {
                    Some(text) => (text.as_str(), ink),
                    None => ("null", muted),
                };
                let (text, at) = line(text, cell(x, down(row), COLUMN), numeric, font::SANS);
                renderer.fill_text(text, at, ink, body);
            }
        }
        fill(renderer, bounds, bounds, unseen(said.finish()));
    }
}

/// Fills what of `area` lies in `clip`.
fn fill(
    renderer: &mut Renderer,
    area: Rectangle,
    clip: Rectangle,
    color: Color,
) {
    if let Some(bounds) = area.intersection(&clip) {
        let quad = Quad {
            bounds,
            ..Quad::default()
        };
        renderer.fill_quad(quad, color);
    }
}

/// Returns a line of text in a `cell` and the point it is set at, numbers to the right.
fn line(
    content: &str,
    cell: Rectangle,
    is_numeric: bool,
    font: Font,
) -> (Text, Point) {
    let (x, align_x) = match is_numeric {
        true => (cell.x + cell.width - PAD, Alignment::Right),
        false => (cell.x + PAD, Alignment::Left),
    };
    let text = Text {
        // a text of several lines on one, as a row is one line high
        content: content
            .lines()
            .collect::<Vec<_>>()
            .join(" "),
        bounds: Size::new(cell.width - 2.0 * PAD, cell.height),
        size: TEXT.into(),
        line_height: LINE_HEIGHT,
        font,
        align_x,
        align_y: Vertical::Center,
        shaping: Shaping::default(),
        wrapping: Wrapping::None,
        ellipsis: Ellipsis::End,
        hint_factor: None,
    };
    (text, Point::new(x, cell.center_y()))
}
