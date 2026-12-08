//! How a menu is drawn: each list a raised sheet of lines, the lit one on a mark.

use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::text::{self, Renderer as _};
use iced::advanced::{Renderer as _, Text, renderer};
use iced::alignment::Vertical;
use iced::widget::canvas::{Frame, Path};
use iced::{Point, Rectangle, Renderer, Size, Theme, Vector};

use super::{Menu, State};
use crate::theme::menu::{self, ARROW, EDGE, LINE, MARK, SIDE, Style, TEXT};
use crate::theme::{LINE_HEIGHT, font, stroke};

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
        list(renderer, &style, self.list(bounds), groups);
        let Some(group) = state.open else {
            return;
        };
        let items = self
            .items_of(group)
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
            list(renderer, &style, self.items(group, bounds), items);
        });
    }
}

/// Draws a list of `lines` in `area`.
fn list<'a>(
    renderer: &mut Renderer,
    style: &Style,
    area: Rectangle,
    lines: impl Iterator<Item = Drawn<'a>>,
) {
    let sheet = renderer::Quad {
        bounds: area,
        border: style.border,
        shadow: style.shadow,
        ..renderer::Quad::default()
    };
    renderer.fill_quad(sheet, style.background);
    for (index, drawn) in lines.enumerate() {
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
            bounds: line.size(),
            size: TEXT.into(),
            line_height: LINE_HEIGHT,
            font: font::SANS,
            align_x,
            align_y: Vertical::Center,
            shaping: text::Shaping::default(),
            wrapping: text::Wrapping::None,
            ellipsis: text::Ellipsis::None,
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
}
