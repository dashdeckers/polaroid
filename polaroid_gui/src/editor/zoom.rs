//! The part of its figure that a gallery shows: what a wheel, a drag and a double press over
//! the picture make of it, which the runner is then asked to draw.

use iced::Point;
use polaroid_core::FrameId;
use polaroid_work::Extent;

use super::Editor;
use crate::Pointed;
use crate::card::gallery::Message;

/// A part of an axis, where 0 is its start in the whole figure and 1 its end.
type Part = (f64, f64);

/// How much of an axis a line of the wheel leaves, turned away from a person.
const STEP: f64 = 0.85;

/// The least and the most of an axis that a view shows, in lengths of the whole.
const LENGTHS: std::ops::RangeInclusive<f64> = 1e-9..=1e3;

impl Editor {
    /// Takes in what the cursor did over the figure of row `row` of `frame`: a move with the
    /// figure held moves it, a wheel shows less or more of it about the cursor, each along the
    /// axes the cursor is on; a double press shows all of it again.
    pub(super) fn zoom(
        &mut self,
        frame: FrameId,
        row: usize,
        message: Message,
    ) {
        let held = (frame.clone(), row);
        let areas = self
            .told
            .pictures
            .get(&held)
            .and_then(|drawn| drawn.hover.as_ref())
            .map_or(&[][..], |hover| &hover.areas);
        let chosen = &mut self.chosen;
        let before = chosen
            .pointed
            .take()
            .filter(|pointed| pointed.frame == frame);
        let pointed = |at: Point, held: [bool; 2]| {
            Some(Pointed {
                frame: frame.clone(),
                at,
                held,
            })
        };
        let view = chosen
            .views
            .get(&frame)
            .copied()
            .unwrap_or(Extent { x: None, y: None });
        let (after, view) = match (message, before) {
            (Message::Moved(at), None) => (pointed(at, [false; 2]), view),
            (Message::Moved(at), Some(before)) => {
                let moved = panel(areas, at).map_or(view, |([wide, tall], _)| {
                    let by = [
                        (before.at.x - at.x) / wide,
                        (at.y - before.at.y) / tall,
                    ];
                    turned(view, before.held, |axis, (from, to)| {
                        let by = f64::from(by[axis]) * (to - from);
                        (from + by, to + by)
                    })
                });
                (pointed(at, before.held), moved)
            }
            (Message::Held(is_held), Some(before)) => {
                let on = panel(areas, before.at).filter(|_| is_held);
                (
                    pointed(before.at, on.map_or([false; 2], |(_, on)| on.map(is_on))),
                    view,
                )
            }
            (Message::Zoomed(lines), Some(before)) => {
                let zoomed = panel(areas, before.at).map_or(view, |(_, on)| {
                    let by = STEP.powf(f64::from(lines));
                    turned(view, on.map(is_on), |axis, (from, to)| {
                        let under = from + f64::from(on[axis]) * (to - from);
                        (under - (under - from) * by, under + (to - under) * by)
                    })
                });
                (Some(before), zoomed)
            }
            (Message::Whole, before) => (before, Extent { x: None, y: None }),
            (_, _) => (None, view),
        };
        chosen.pointed = after;
        match view {
            Extent { x: None, y: None } => chosen
                .views
                .remove(&frame),
            view => chosen
                .views
                .insert(frame, view),
        };
    }
}

/// Returns whether a place along an axis is on it: from its start to its end.
fn is_on(along: f32) -> bool {
    (0.0..=1.0).contains(&along)
}

/// Returns the panel of `areas` that `at` is in or nearest to: how wide and tall its plot
/// area is, and where `at` is along its width and up its height, from 0 to 1 inside it.
fn panel(
    areas: &[[f32; 4]],
    at: Point,
) -> Option<([f32; 2], [f32; 2])> {
    let off = |(_, on): &([f32; 2], [f32; 2])| -> f32 {
        on.iter()
            .map(|along| (along - along.clamp(0.0, 1.0)).abs())
            .sum()
    };
    areas
        .iter()
        .map(|[left, top, right, bottom]| {
            let size = [right - left, bottom - top];
            let on = [
                (at.x - left) / size[0],
                (bottom - at.y) / size[1],
            ];
            (size, on)
        })
        .min_by(|a, b| off(a).total_cmp(&off(b)))
}

/// Returns `view` with the part of each of `axes` that `change` makes of it, the horizontal
/// being axis 0; a part too short or too long to draw leaves the axis as it was.
fn turned(
    view: Extent,
    axes: [bool; 2],
    change: impl Fn(usize, Part) -> Part,
) -> Extent {
    let part = |axis: usize, part: Option<Part>| {
        let was = part.unwrap_or((0.0, 1.0));
        let (from, to) = change(axis, was);
        let is_new = axes[axis] && (from, to) != was && LENGTHS.contains(&(to - from));
        match is_new {
            true => Some((from, to)),
            false => part,
        }
    };
    Extent {
        x: part(0, view.x),
        y: part(1, view.y),
    }
}
