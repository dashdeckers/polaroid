//! An icon: boxes over the lines that join them, drawn small in the middle of its room.

use iced::widget::canvas;
use iced::widget::canvas::{Frame, Geometry, Path, Program, Stroke};
use iced::{Element, Fill, Point, Rectangle, Renderer, Size, Theme, Vector, Widget, mouse};

use crate::theme::{Scheme, stroke};

/// What an icon shows, in the measure of what it is a small picture of.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Icon {
    pub boxes: Vec<Rectangle>,
    /// Each line by its two ends; a box hides what of a line lies under it.
    pub lines: Vec<(Point, Point)>,
}

/// An icon, and the most of its measure that it is drawn at.
struct Drawn<'a>(&'a Icon, f32);

/// Returns `icon` drawn as large as the room it fills takes, and at `most` of its measure.
pub fn icon<'a, Message: 'a>(
    icon: &'a Icon,
    most: f32,
) -> Element<'a, Message> {
    canvas(Drawn(icon, most))
        .width(Fill)
        .height(Fill)
        .boxed()
}

impl<Message> Program<Message> for Drawn<'_> {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let scheme = Scheme::of(theme);
        let Drawn(icon, most) = *self;
        let far = |drawn: &Rectangle| drawn.position() + Vector::from(drawn.size());
        let points: Vec<Point> = icon
            .lines
            .iter()
            .flat_map(|(from, to)| [*from, *to])
            .chain(
                icon.boxes
                    .iter()
                    .flat_map(|drawn| [drawn.position(), far(drawn)]),
            )
            .collect();
        let reach = |pick: fn(f32, f32) -> f32, from: f32| {
            points
                .iter()
                .fold((from, from), |(x, y), point| {
                    (pick(x, point.x), pick(y, point.y))
                })
        };
        let (left, top) = reach(f32::min, f32::INFINITY);
        let (right, bottom) = reach(f32::max, f32::NEG_INFINITY);
        // a point less than its room and on half points, so that a line of one point lies on
        // whole pixels and within its room
        let scale = most
            .min((bounds.width - 1.0) / (right - left))
            .min((bounds.height - 1.0) / (bottom - top));
        let at = |point: Point| {
            let across = bounds.width / 2.0 + (point.x - (left + right) / 2.0) * scale;
            let down = bounds.height / 2.0 + (point.y - (top + bottom) / 2.0) * scale;
            Point::new(across.floor() + 0.5, down.floor() + 0.5)
        };
        let lines = Path::new(|path| {
            for (from, to) in &icon.lines {
                path.move_to(at(*from));
                path.line_to(at(*to));
            }
        });
        let boxes = Path::new(|path| {
            for drawn in &icon.boxes {
                let (corner, far) = (at(drawn.position()), at(far(drawn)));
                path.rectangle(corner, Size::new(far.x - corner.x, far.y - corner.y));
            }
        });
        let line = Stroke::default()
            .with_width(stroke::THIN)
            .with_color(scheme.on_surface_variant);
        let mut frame = Frame::new(renderer, bounds.size());
        frame.stroke(&lines, line);
        // a box is filled as the well it lies in, which hides the lines under it
        frame.fill(&boxes, scheme.surface_container_lowest);
        frame.stroke(&boxes, line);
        vec![frame.into_geometry()]
    }
}
