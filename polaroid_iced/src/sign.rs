//! Signs: what a small round button shows in place of a word, drawn and not set in a face.

use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_3, FRAC_PI_4};

use iced::widget::canvas::path::Arc;
use iced::widget::canvas::{Frame, Geometry, Path, Program, Stroke};
use iced::widget::{Button, button, canvas, center};
use iced::{Point, Radians, Rectangle, Renderer, Size, Theme, Vector, Widget, mouse};

use crate::theme::{self, Scheme, control, line, size, stroke};

/// What a sign shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// A small table: what keeps a frame and shows its rows.
    Table,
    /// A square: what stops.
    Square,
    /// An arrow to the left: what opens a tile, back beside its plate.
    Left,
    /// An arrow down: what closes what lies open under it.
    Down,
    /// A cross: what deletes.
    Cross,
    /// Six dots: what a line is gripped by, to drag it.
    Grip,
    /// A lens: the glass, which rings cards by what they bear.
    Lens,
    /// A sun and a moon: what turns a window light, and dark.
    Sun,
    Moon,
    /// An arrow that turns back, and one that turns forward: a step.
    Back,
    Forward,
}

/// A sign, whether what it stands for is on, which fills it, and whether it is pale.
struct Drawn(Sign, bool, bool);

/// Returns a small round button of `sign`, filled while what it stands for `is_on`.
pub fn signed<'a, Message: Clone + 'a>(
    sign: Sign,
    is_on: bool,
) -> Button<'a, Message> {
    let extent = Size::new(control::S, control::S);
    sized(Drawn(sign, is_on, false), control::SIGN, extent)
}

/// Returns a round button of `sign` as tall as a pill, its sign as much larger.
pub fn large<'a, Message: Clone + 'a>(
    sign: Sign,
    is_on: bool,
) -> Button<'a, Message> {
    let extent = Size::new(control::M, control::M);
    sized(
        Drawn(sign, is_on, false),
        control::SIGN * (control::M / control::S),
        extent,
    )
}

/// Returns a tonal button of `sign` as tall as a pill that tells `message`, and is pale and takes no
/// press where there is none.
pub fn offered<'a, Message: Clone + 'a>(
    sign: Sign,
    message: Option<Message>,
) -> Button<'a, Message> {
    let extent = Size::new(control::S, control::M);
    sized(Drawn(sign, false, message.is_none()), control::SIGN, extent)
        .style(theme::button::tonal)
        .on_press_maybe(message)
}

/// Returns the grip of a value in a line of code: six dots no wider than they are, in a
/// button as tall as the line.
pub fn grip<'a, Message: Clone + 'a>() -> Button<'a, Message> {
    let extent = Size::new(control::GRIP.width, line(size::TEXT));
    sized(Drawn(Sign::Grip, false, false), control::GRIP, extent)
}

/// Returns a round button of `extent` whose sign, `shown`, is drawn as large as `drawn`.
fn sized<'a, Message: Clone + 'a>(
    shown: Drawn,
    drawn: Size,
    extent: Size,
) -> Button<'a, Message> {
    let style = match (shown.0, shown.1) {
        (Sign::Cross, _) => theme::button::danger,
        (_, true) => theme::button::filled,
        (_, false) => theme::button::icon,
    };
    let drawn = canvas(shown)
        .width(drawn.width)
        .height(drawn.height);
    button(center(drawn).boxed())
        .width(extent.width)
        .height(extent.height)
        .padding(0)
        .style(style)
}

impl<Message> Program<Message> for Drawn {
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
        let Drawn(sign, is_on, is_pale) = *self;
        let color = match (sign, is_on) {
            _ if is_pale => scheme.outline,
            (Sign::Cross, _) => scheme.error.color,
            (_, true) => scheme.primary.on,
            (_, false) => scheme.on_surface_variant,
        };
        let Size { width, height } = bounds.size();
        // half a point in, so that a line of one point lies on whole pixels
        let (left, top, right, bottom) = (0.5, 0.5, width - 0.5, height - 0.5);
        let middle = Point::new(width / 2.0, height / 2.0);
        let side = height - 1.0;
        let square = Path::rectangle(
            Point::new(middle.x - side / 2.0, top),
            Size::new(side, side),
        );
        let lines = |ends: &[(Point, Point)]| {
            Path::new(|path| {
                for (from, to) in ends {
                    path.move_to(*from);
                    path.line_to(*to);
                }
            })
        };
        let triangle = |corners: [Point; 3]| {
            Path::new(|path| {
                path.move_to(corners[0]);
                path.line_to(corners[1]);
                path.line_to(corners[2]);
                path.close();
            })
        };
        let (shape, is_filled) = match sign {
            Sign::Table => {
                let table = Path::new(|path| {
                    path.rectangle(Point::new(left, top), Size::new(width - 1.0, height - 1.0));
                    path.move_to(Point::new(left, 4.0));
                    path.line_to(Point::new(right, 4.0));
                    path.move_to(Point::new(5.0, 4.0));
                    path.line_to(Point::new(5.0, bottom));
                });
                (table, false)
            }
            Sign::Square => (square, is_on),
            Sign::Left => {
                let corners = [
                    Point::new(middle.x + side / 4.0, top),
                    Point::new(middle.x + side / 4.0, bottom),
                    Point::new(middle.x - side / 4.0, middle.y),
                ];
                (triangle(corners), true)
            }
            Sign::Down => {
                let corners = [
                    Point::new(middle.x - side / 2.0, middle.y - side / 4.0),
                    Point::new(middle.x + side / 2.0, middle.y - side / 4.0),
                    Point::new(middle.x, middle.y + side / 4.0),
                ];
                (triangle(corners), true)
            }
            Sign::Cross => {
                let (start, end) = (middle.x - side / 2.0, middle.x + side / 2.0);
                let cross = lines(&[
                    (Point::new(start, top), Point::new(end, bottom)),
                    (Point::new(start, bottom), Point::new(end, top)),
                ]);
                (cross, false)
            }
            Sign::Grip => {
                let grip = Path::new(|path| {
                    for dot in 0..6_u8 {
                        let across = f32::from(dot % 2) * 5.0 - 2.5;
                        let down = (f32::from(dot / 2) - 1.0) * 4.0;
                        path.circle(middle + Vector::new(across, down), 1.0);
                    }
                });
                (grip, true)
            }
            Sign::Lens => {
                let lens = Path::new(|path| {
                    let center = middle - Vector::new(1.5, 1.5);
                    let reach = Vector::new(1.0, 1.0) * (side / 3.0 * FRAC_1_SQRT_2);
                    path.circle(center, side / 3.0);
                    path.move_to(center + reach);
                    path.line_to(Point::new(middle.x + side / 2.0, bottom));
                });
                (lens, false)
            }
            Sign::Sun => {
                let sun = Path::new(|path| {
                    path.circle(middle, side / 5.0);
                    for ray in 0..8 {
                        let (down, across) = (FRAC_PI_4 * ray as f32).sin_cos();
                        let out = |far: f32| middle + Vector::new(across, down) * far;
                        path.move_to(out(0.35 * side));
                        path.line_to(out(side / 2.0));
                    }
                });
                (sun, false)
            }
            Sign::Moon => {
                // most of a circle, and from its one end back to the other a curve that bows in
                let moon = Path::new(|path| {
                    path.arc(Arc {
                        center: middle,
                        radius: side / 2.0,
                        start_angle: Radians(FRAC_PI_3),
                        end_angle: Radians(5.0 * FRAC_PI_3),
                    });
                    let horn = Vector::new(side / 4.0, 0.43 * side);
                    path.quadratic_curve_to(middle - Vector::new(0.3 * side, 0.0), middle + horn);
                });
                (moon, true)
            }
            Sign::Back | Sign::Forward => {
                // the one is the other in a mirror
                let across = [side, -side][usize::from(sign == Sign::Back)];
                let on = |right: f32, down: f32| middle + Vector::new(right * across, down * side);
                let turn = Path::new(|path| {
                    path.move_to(on(-0.6, 0.4));
                    path.quadratic_curve_to(on(-0.3, -0.5), on(0.6, 0.0));
                    path.move_to(on(0.6, -0.5));
                    path.line_to(on(0.6, 0.0));
                    path.line_to(on(0.1, 0.0));
                });
                (turn, false)
            }
        };
        // iced rounds no centre, and a line of one point is sharp only from a whole pixel: the next
        let whole = Vector::new(bounds.x.ceil() - bounds.x, bounds.y.ceil() - bounds.y);
        let mut frame = Frame::new(renderer, Size::new(width + 1.0, height + 1.0));
        frame.translate(whole);
        match is_filled {
            true => frame.fill(&shape, color),
            false => frame.stroke(
                &shape,
                Stroke::default()
                    .with_color(color)
                    .with_width(stroke::THIN),
            ),
        }
        vec![frame.into_geometry()]
    }
}
