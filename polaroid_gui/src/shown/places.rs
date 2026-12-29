//! Where the cards lie: where the file says, and the place a node is given that it says none of.

use std::cell::LazyCell;
use std::collections::HashMap;
use std::iter;

use iced::{Point, Rectangle, Vector};
use polaroid_core::{Document, Node, NodeId};
use polaroid_edit::{Came, List, Spot};
use serde_json::json;

use super::card::area;
use crate::theme::tile::{BELOW, BESIDE, EDGE, SPREAD};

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

/// Gives each node of `document` that has no place the one it is seen at, in the file's own list
/// and in each group, and moves what `came` new on where it lies on the corner of a card.
pub(crate) fn placed(
    document: &mut Document,
    came: &Came,
) {
    let from = |list: List| {
        came.nodes
            .get(&list)
            .map_or(&[][..], Vec::as_slice)
    };
    settled(&mut document.nodes, from(List::File));
    for (name, group) in &mut document.groups {
        settled(&mut group.nodes, from(List::Group(name.clone())));
    }
}

/// Gives each of `nodes` that has no place the one it is seen at. Those that came `from` nowhere
/// go on where one of them lies on the corner of a card.
pub(crate) fn settled(
    nodes: &mut [Node],
    from: &[Option<Spot>],
) {
    let lie = |is_new: bool| -> Vec<Point> {
        iter::zip(&*nodes, from)
            .filter(|(_, from)| from.is_none() == is_new)
            .filter_map(|(node, _)| said(node))
            .collect()
    };
    let by = aside(&lie(true), &lie(false));
    // what came together keeps its distances
    for (node, from) in iter::zip(&mut *nodes, from) {
        if let (Some(at), None) = (said(node), from) {
            put(node, at + by);
        }
    }
    let places = places(nodes);
    for (node, at) in iter::zip(nodes, places) {
        if said(node).is_none() {
            put(node, at);
        }
    }
}

/// Writes into the `ui` of `node` that it lies at `at`, in whole numbers.
fn put(
    node: &mut Node,
    at: Point,
) {
    // what stands there beside an object is no `ui` of an editor's
    if !node.ui.is_object() {
        node.ui = json!({});
    }
    node.ui["x"] = json!(at.x.round() as i64);
    node.ui["y"] = json!(at.y.round() as i64);
}

/// Returns how far what comes to lie at `brought` goes on, a step right and down at a time, until
/// none of it lies within half a step of one of `there`, corner from corner.
fn aside(
    brought: &[Point],
    there: &[Point],
) -> Vector {
    let is_near = |off: Vector| off.x.abs() < SPREAD / 2.0 && off.y.abs() < SPREAD / 2.0;
    let is_on = |at: Point| {
        there
            .iter()
            .any(|lies| is_near(at - *lies))
    };
    let mut by = Vector::ZERO;
    while brought
        .iter()
        .any(|at| is_on(*at + by))
    {
        by += Vector::new(SPREAD, SPREAD);
    }
    by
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
