//! Where the cards lie: where the file says, and the place a node is given that it says none of.

use std::cell::LazyCell;
use std::collections::HashMap;
use std::iter;

use iced::{Point, Rectangle};
use polaroid_core::{Document, Node, NodeId};
use serde_json::json;

use super::card::area;
use crate::theme::tile::{BELOW, BESIDE, EDGE};

/// Returns where each of `nodes` lies: where its `ui` says, else beside the cards it is wired
/// with, under the last there.
pub(super) fn places(nodes: &[Node]) -> Vec<Point> {
    let mut cards: Vec<Option<Rectangle>> = nodes
        .iter()
        .map(|node| Some(Rectangle::new(said(node)?, area(node))))
        .collect();
    let around = cards
        .iter()
        .flatten()
        .copied()
        .reduce(|all, card| all.union(&card));
    let mut unplaced: Vec<usize> = (0..nodes.len())
        .filter(|at| cards[*at].is_none())
        .collect();
    // what a card reads is laid before it, and a file placed whole finds no columns
    let columns = LazyCell::new(|| columns(nodes));
    unplaced.sort_by_key(|at| columns[&nodes[*at].id]);
    for at in unplaced {
        let size = area(&nodes[at]);
        let lie = || iter::zip(nodes, &cards).filter_map(|(node, card)| Some((node, (*card)?)));
        let reads = |node: &Node, id: &NodeId| {
            node.inputs
                .iter()
                .flatten()
                .any(|frame| frame.node == *id)
        };
        // right of all it reads, and what reads nothing left of all that read it
        let right = lie()
            .filter(|(node, _)| reads(&nodes[at], &node.id))
            .map(|(_, card)| card.x + card.width + BESIDE)
            .reduce(f32::max);
        let left = lie()
            .filter(|(node, _)| reads(node, &nodes[at].id))
            .map(|(_, card)| card.x - BESIDE - size.width)
            .reduce(f32::min);
        let x = right
            .or(left)
            .unwrap_or_else(|| around.map_or(EDGE, |all| all.x.min(EDGE)));
        let y = lie()
            .filter(|(_, card)| card.x < x + size.width + BELOW && x < card.x + card.width + BELOW)
            .map(|(_, card)| card.y + card.height + BELOW)
            .reduce(f32::max)
            .unwrap_or_else(|| around.map_or(EDGE, |all| all.y));
        cards[at] = Some(Rectangle::new(Point::new(x, y), size));
    }
    cards
        .iter()
        .flatten()
        .map(Rectangle::position)
        .collect()
}

/// Gives each node of `document` that has no place the one it is seen at: in the file's own list
/// and in each group.
pub(crate) fn placed(document: &mut Document) {
    settled(&mut document.nodes);
    for (_, group) in &mut document.groups {
        settled(&mut group.nodes);
    }
}

/// Gives each of `nodes` that has no place the one it is seen at, in whole numbers.
pub(crate) fn settled(nodes: &mut [Node]) {
    let places = places(nodes);
    for (node, at) in iter::zip(nodes, places) {
        if said(node).is_none() {
            // what stands there beside an object is no `ui` of an editor's
            if !node.ui.is_object() {
                node.ui = json!({});
            }
            node.ui["x"] = json!(at.x.round() as i64);
            node.ui["y"] = json!(at.y.round() as i64);
        }
    }
}

/// Returns where the `ui` of `node` says it lies, if it says.
fn said(node: &Node) -> Option<Point> {
    let axis = |name| {
        Some(
            node.ui
                .get(name)?
                .as_f64()? as f32,
        )
    };
    Some(Point::new(axis("x")?, axis("y")?))
}

/// Returns the column of each of `nodes`: one right of the last it reads, and a source the first.
fn columns(nodes: &[Node]) -> HashMap<&NodeId, usize> {
    let mut columns = HashMap::new();
    // as many passes as there are nodes settle any order of them, and end a ring of wires
    for _ in nodes {
        let mut is_settled = true;
        for node in nodes {
            let column = node
                .inputs
                .iter()
                .flatten()
                .filter_map(|frame| columns.get(&frame.node))
                .max()
                .map_or(0, |column| column + 1);
            is_settled &= columns.insert(&node.id, column) == Some(column);
        }
        if is_settled {
            break;
        }
    }
    columns
}
