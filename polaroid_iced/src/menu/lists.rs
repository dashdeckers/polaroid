//! Where the lists of a menu lie in its room, and what of them is at a point.

use iced::{Point, Rectangle, Size};

use super::Menu;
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
    /// Returns the list of the groups, moved up and left as far as it takes to lie in `bounds`.
    pub(super) fn list(
        &self,
        bounds: Rectangle,
    ) -> Rectangle {
        let size = Size::new(self.width, tall(self.groups.len()));
        let at = Point::new(bounds.x + self.at.x, bounds.y + self.at.y);
        within(Rectangle::new(at, size), bounds)
    }

    /// Returns the list of the items of the group at `group`: beside its line, on the side that
    /// has the room, its first item level with its group.
    pub(super) fn items(
        &self,
        group: usize,
        bounds: Rectangle,
    ) -> Rectangle {
        let list = self.list(bounds);
        let width = self
            .widths
            .get(group)
            .copied()
            .unwrap_or_default();
        let lines = self
            .items_of(group)
            .len();
        let x = match list.x + list.width + width <= bounds.x + bounds.width {
            true => list.x + list.width - 1.0,
            false => list.x - width + 1.0,
        };
        let at = Point::new(x, list.y + group as f32 * LINE);
        within(Rectangle::new(at, Size::new(width, tall(lines))), bounds)
    }

    /// Returns what of the menu is at `point` while the group at `open` is open.
    pub(super) fn hit(
        &self,
        open: Option<usize>,
        point: Point,
        bounds: Rectangle,
    ) -> Hit {
        let line = |list: Rectangle, lines: usize| {
            let line = ((point.y - list.y - EDGE) / LINE).floor();
            (line >= 0.0 && (line as usize) < lines).then_some(line as usize)
        };
        let items = open
            .map(|group| (self.items(group, bounds), self.items_of(group)))
            .filter(|(items, _)| items.contains(point));
        let list = self.list(bounds);
        match items {
            Some((items, held)) => line(items, held.len()).map_or(Hit::Edge, Hit::Item),
            None if list.contains(point) => {
                line(list, self.groups.len()).map_or(Hit::Edge, Hit::Group)
            }
            None => Hit::Beside,
        }
    }

    /// Returns whether a cursor that was at `from` and is at `point` heads for the items of
    /// the group at `open`: it is in the triangle of where it was and their two near corners.
    pub(super) fn heads_for(
        &self,
        open: usize,
        from: Point,
        point: Point,
        bounds: Rectangle,
    ) -> bool {
        let (items, list) = (self.items(open, bounds), self.list(bounds));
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
