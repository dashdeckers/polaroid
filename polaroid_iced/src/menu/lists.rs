//! Where the lists of a menu lie in its room, and what of them is at a point.

use std::ops::Range;

use iced::mouse::ScrollDelta;
use iced::{Point, Rectangle, Size};

use super::{Menu, State};
use crate::theme::menu::{EDGE, LINE};

/// What of a menu is at a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Hit {
    Group(usize),
    /// An item of the group that is open.
    Item(usize),
    /// A list, but none of its lines.
    Edge,
    Beside,
}

impl<Message> Menu<Message> {
    /// Returns which of the groups are in sight in `bounds` as `state` has it, and which items of
    /// the one that is open: of each as many as have room, and one at the least.
    pub(super) fn seen(
        &self,
        state: &State,
        bounds: Rectangle,
    ) -> (Range<usize>, Range<usize>) {
        let room = ((bounds.height - 2.0 * EDGE) / LINE) as usize;
        let seen = |first: usize, lines: usize| {
            let shown = lines.min(room.max(1));
            let first = first.min(lines - shown);
            first..first + shown
        };
        let items = self
            .items_of(state.open)
            .len();
        (
            seen(state.first.0, self.groups.len()),
            seen(state.first.1, items),
        )
    }

    /// Returns the list of the groups, moved up and left as far as it takes to lie in `bounds`.
    pub(super) fn list(
        &self,
        state: &State,
        bounds: Rectangle,
    ) -> Rectangle {
        let (groups, _) = self.seen(state, bounds);
        let size = Size::new(self.width, tall(groups.len()));
        let at = Point::new(bounds.x + self.at.x, bounds.y + self.at.y);
        within(Rectangle::new(at, size), bounds)
    }

    /// Returns the list of the items of the group that is open: beside its line, on the side that
    /// has the room and no wider than that, its first item level with its group.
    pub(super) fn items(
        &self,
        state: &State,
        bounds: Rectangle,
    ) -> Option<Rectangle> {
        let group = state.open?;
        let (groups, items) = self.seen(state, bounds);
        let list = self.list(state, bounds);
        let left = list.x - bounds.x;
        let right = bounds.width - left - list.width;
        let width = self
            .widths
            .get(group)?
            .min(left.max(right));
        let x = match width <= right {
            true => list.x + list.width - 1.0,
            false => list.x - width + 1.0,
        };
        let at = Point::new(x, list.y + (group as f32 - groups.start as f32) * LINE);
        let size = Size::new(width, tall(items.len()));
        Some(within(Rectangle::new(at, size), bounds))
    }

    /// Returns what of the menu is at `point` as `state` has it.
    pub(super) fn hit(
        &self,
        state: &State,
        point: Point,
        bounds: Rectangle,
    ) -> Hit {
        let line = |list: Rectangle, mut seen: Range<usize>| {
            let line = ((point.y - list.y - EDGE) / LINE).floor();
            seen.nth(line as usize)
                .filter(|_| line >= 0.0)
        };
        let (groups, items) = self.seen(state, bounds);
        let over = self
            .items(state, bounds)
            .filter(|list| list.contains(point));
        let list = self.list(state, bounds);
        match over {
            Some(list) => line(list, items).map_or(Hit::Edge, Hit::Item),
            None if list.contains(point) => line(list, groups).map_or(Hit::Edge, Hit::Group),
            None => Hit::Beside,
        }
    }

    /// Returns whether a cursor that was at `from` and is at `point` heads for the items of
    /// the group that is open: it is in the triangle of where it was and their two near corners.
    pub(super) fn heads_for(
        &self,
        state: &State,
        from: Point,
        point: Point,
        bounds: Rectangle,
    ) -> bool {
        let Some(items) = self.items(state, bounds) else {
            return false;
        };
        let list = self.list(state, bounds);
        let near = match items.x > list.x {
            true => items.x,
            false => items.x + items.width,
        };
        let corners = [
            Point::new(near, items.y),
            Point::new(near, items.y + items.height),
        ];
        is_between(point, from, corners)
    }
}

/// Returns by how many whole lines of the height `line` the wheel moves a list up.
pub(crate) fn turned(
    delta: ScrollDelta,
    line: f32,
) -> f32 {
    let by = match delta {
        ScrollDelta::Lines { y, .. } => y,
        ScrollDelta::Pixels { y, .. } => y / line,
    };
    by.signum() * by.abs().ceil()
}

/// Returns the height of a list of `lines`.
fn tall(lines: usize) -> f32 {
    lines as f32 * LINE + 2.0 * EDGE
}

/// Returns `rectangle` moved up and left as far as it takes to end inside `bounds`, but not out
/// of them at their top and left.
fn within(
    rectangle: Rectangle,
    bounds: Rectangle,
) -> Rectangle {
    let x = rectangle
        .x
        .min(bounds.x + bounds.width - rectangle.width)
        .max(bounds.x);
    let y = rectangle
        .y
        .min(bounds.y + bounds.height - rectangle.height)
        .max(bounds.y);
    Rectangle { x, y, ..rectangle }
}

/// Returns whether `point` lies in the triangle of `from` and `corners`, and is not `from`.
fn is_between(
    point: Point,
    from: Point,
    corners: [Point; 2],
) -> bool {
    let side = |a: Point, b: Point| (point.x - b.x) * (a.y - b.y) - (a.x - b.x) * (point.y - b.y);
    let sides = [
        side(from, corners[0]),
        side(corners[0], corners[1]),
        side(corners[1], from),
    ];
    let is_left = sides
        .iter()
        .all(|side| *side <= 0.0);
    let is_right = sides
        .iter()
        .all(|side| *side >= 0.0);
    point != from && (is_left || is_right)
}
