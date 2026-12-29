//! How a menu is drawn: each list a raised sheet of lines, the lit one on a mark.

use std::ops::Range;

use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::text::{self, Renderer as _};
use iced::advanced::{Renderer as _, Text, renderer};
use iced::alignment::Vertical;
use iced::widget::canvas::{Frame, Path};
use iced::{Color, Point, Rectangle, Renderer, Size, Theme, Vector, border};

use super::{Menu, State};
use crate::theme::menu::{self, ARROW, EDGE, LINE, MARK, SIDE, Style, TEXT};
use crate::theme::{LINE_HEIGHT, font, radius, spacing, stroke};

/// A line as it is drawn: what it reads, what is said at its end, and whether it is lit and
/// opens a list.
struct Drawn<'a> {
    label: &'a str,
    aside: &'a str,
    is_lit: bool,
    opens: bool,
}

impl<Message> Menu<Message> {
    /// Draws the list of the groups, and over it the items of the group that is open.
    pub(super) fn paint(
        &self,
        state: &State,
        renderer: &mut Renderer,
        theme: &Theme,
        bounds: Rectangle,
    ) {
        let style = menu::list(theme);
        let groups = self
            .groups
            .iter()
            .enumerate()
            .map(|(group, (label, _))| Drawn {
                label,
                aside: "",
                is_lit: state.open == Some(group),
                opens: true,
            });
        let (shown, seen) = self.seen(state, bounds);
        list(renderer, &style, self.list(state, bounds), shown, groups);
        let Some(area) = self.items(state, bounds) else {
            return;
        };
        let items = self
            .items_of(state.open)
            .iter()
            .enumerate()
            .map(|(item, held)| Drawn {
                label: &held.label,
                aside: &held.aside,
                is_lit: state.item == Some(item),
                opens: false,
            });
        // over the list of the groups, where the two meet
        renderer.with_layer(bounds, |renderer| {
            list(renderer, &style, area, seen, items);
        });
    }
}

/// Draws those of the `lines` of a list that are `shown`, in `area`, with a bar where there are
/// more.
fn list<'a>(
    renderer: &mut Renderer,
    style: &Style,
    area: Rectangle,
    shown: Range<usize>,
    lines: impl ExactSizeIterator<Item = Drawn<'a>>,
) {
    let sheet = renderer::Quad {
        bounds: area,
        border: style.border,
        shadow: style.shadow,
        ..renderer::Quad::default()
    };
    renderer.fill_quad(sheet, style.background);
    let all = lines.len();
    for (index, drawn) in lines
        .skip(shown.start)
        .take(shown.len())
        .enumerate()
    {
        let line = Rectangle {
            x: area.x + stroke::THIN,
            y: area.y + EDGE + index as f32 * LINE,
            width: area.width - 2.0 * stroke::THIN,
            height: LINE,
        };
        let ink = match drawn.is_lit {
            true => style.on_lit,
            false => style.text,
        };
        if drawn.is_lit {
            let mark = renderer::Quad {
                bounds: line.shrink([
                    stroke::THIN,
                    EDGE - stroke::THIN,
                ]),
                border: style.mark,
                ..renderer::Quad::default()
            };
            renderer.fill_quad(mark, style.lit);
        }
        let written = |content: &str, align_x| Text {
            content: content.to_owned(),
            bounds: Size::new(line.width - SIDE - spacing::S, LINE),
            size: TEXT.into(),
            line_height: LINE_HEIGHT,
            font: font::SANS,
            align_x,
            align_y: Vertical::Center,
            shaping: text::Shaping::default(),
            wrapping: text::Wrapping::None,
            ellipsis: text::Ellipsis::End,
            hint_factor: None,
        };
        let (middle, end) = (line.y + LINE / 2.0, line.x + line.width - SIDE);
        let label = written(drawn.label, text::Alignment::Left);
        renderer.fill_text(label, Point::new(line.x + SIDE, middle), ink, line);
        let aside = match drawn.is_lit {
            true => style.on_lit,
            false => style.aside,
        };
        let said = written(drawn.aside, text::Alignment::Right);
        renderer.fill_text(said, Point::new(end, middle), aside, line);
        if drawn.opens {
            // an arrow to the right, drawn and not set, as the signs of the toolkit are
            let mut frame = Frame::new(renderer, Size::new(ARROW, ARROW));
            let arrow = Path::new(|path| {
                path.move_to(Point::new(ARROW / 4.0, 0.0));
                path.line_to(Point::new(ARROW * 3.0 / 4.0, ARROW / 2.0));
                path.line_to(Point::new(ARROW / 4.0, ARROW));
                path.close();
            });
            frame.fill(&arrow, ink);
            let at = Vector::new(line.x + line.width - MARK, middle - ARROW / 2.0);
            renderer.with_translation(at, |renderer| {
                renderer.draw_geometry(frame.into_geometry());
            });
        }
    }
    bar(renderer, area, style.aside, shown, all);
}

/// The room at the right of a list for the bar that says which of its lines are in sight.
pub(crate) const BAR: f32 = 10.0;

/// Draws the bar of a list in `area` of which so many of `all` lines are `shown`; a list that
/// shows them all has none.
pub(crate) fn bar(
    renderer: &mut Renderer,
    area: Rectangle,
    ink: Color,
    shown: Range<usize>,
    all: usize,
) {
    if shown.len() == all {
        return;
    }
    let part = |of: usize| (area.height - 2.0 * EDGE) * of as f32 / all as f32;
    let bar = renderer::Quad {
        bounds: Rectangle {
            x: area.x + area.width - (BAR + stroke::MEDIUM) / 2.0,
            y: area.y + EDGE + part(shown.start),
            width: stroke::MEDIUM,
            height: part(shown.len()),
        },
        border: border::rounded(radius::FULL),
        ..renderer::Quad::default()
    };
    renderer.fill_quad(bar, ink);
}
