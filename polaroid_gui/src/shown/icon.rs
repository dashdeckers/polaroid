//! The icon on a plate: a box on a line for a block, and for a group its nodes as they lie.

use iced::{Point, Rectangle, Vector};
use polaroid_core::{Node, NodeId};
use polaroid_iced::Icon;

use super::places::places;
use crate::theme::tile::SIZE;

/// Returns the icon of a block: one tile, and a line through it as far again to each side.
pub(super) fn block() -> Icon {
    let tile = Rectangle::with_size(SIZE);
    let reach = Vector::new(1.5 * SIZE.width, 0.0);
    Icon {
        boxes: vec![tile],
        lines: vec![(tile.center() - reach, tile.center() + reach)],
    }
}

/// Returns the icon of a group of `nodes`: a tile where each lies, and a line for each wire.
pub(super) fn group(nodes: &[Node]) -> Icon {
    let boxes: Vec<Rectangle> = places(nodes)
        .into_iter()
        .map(|place| Rectangle::new(place, SIZE))
        .collect();
    // of two nodes of one id, a frame reads the first
    let of = |id: &NodeId| {
        let nth = nodes
            .iter()
            .position(|node| node.id == *id)?;
        boxes.get(nth)
    };
    let side = |tile: &Rectangle, across: f32| Point::new(tile.x + across, tile.center_y());
    let lines = nodes
        .iter()
        .zip(&boxes)
        .flat_map(|(node, to)| {
            node.inputs
                .iter()
                .flatten()
                .map(move |frame| (frame, to))
        })
        .filter_map(|(frame, to)| Some((side(of(&frame.node)?, SIZE.width), side(to, 0.0))))
        .collect();
    Icon { boxes, lines }
}
