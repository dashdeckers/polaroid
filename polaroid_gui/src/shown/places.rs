//! Where the cards lie: where the file says, and a first place for a node it says nothing of.

use std::collections::HashMap;

use iced::Point;
use polaroid_core::{Node, NodeId};

use crate::theme::tile::{BELOW, BESIDE, EDGE, SIZE};

/// Returns where each of `nodes` lies: where its `ui` says, else under the last in its column.
pub(super) fn places(nodes: &[Node]) -> Vec<Point> {
    // the columns are found for the first node that needs one, so a file placed whole finds none
    let mut columns = None;
    let mut tops = HashMap::new();
    let mut first = |node: &Node| {
        let column = columns
            .get_or_insert_with(|| self::columns(nodes))
            .get(&node.id)
            .copied()
            .unwrap_or_default();
        let top = tops
            .entry(column)
            .or_insert(EDGE);
        let place = Point::new(EDGE + column as f32 * (SIZE.width + BESIDE), *top);
        *top += SIZE.height + BELOW;
        place
    };
    nodes
        .iter()
        .map(|node| said(node).unwrap_or_else(|| first(node)))
        .collect()
}

/// Returns the first place of each of `nodes` whose `ui` says none, by its id.
pub(crate) fn firsts(nodes: &[Node]) -> HashMap<&NodeId, Point> {
    nodes
        .iter()
        .zip(places(nodes))
        .filter(|(node, _)| said(node).is_none())
        .map(|(node, place)| (&node.id, place))
        .collect()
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
