//! The wires of the canvas: one for each input that reads an output of a card shown.

use std::collections::HashMap;

use indexmap::IndexMap;
use polaroid_core::{FrameId, Node};
use polaroid_iced::Wire;

use super::Card;
use crate::Key;

/// Returns a wire for each input of `nodes` that reads an output of one of `cards`, their cards.
pub(super) fn wires(
    nodes: &[Node],
    cards: &IndexMap<Key, Card>,
) -> Vec<Wire<Key>> {
    // of two nodes of one id, a frame reads the first
    let mut by_id = HashMap::new();
    for (key, card) in cards {
        by_id
            .entry(&card.id)
            .or_insert((*key, card));
    }
    let wire = |(to, frame): ((Key, usize), &FrameId)| {
        let (from, card) = by_id.get(&frame.node)?;
        let output = card
            .outputs
            .iter()
            .position(|output| *output == frame.output)?;
        Some(Wire {
            from: (*from, output),
            to,
        })
    };
    cards
        .keys()
        .zip(nodes)
        .flat_map(|(key, node)| {
            node.inputs
                .iter()
                .enumerate()
                .filter_map(|(input, frame)| Some(((*key, input), frame.as_ref()?)))
        })
        .filter_map(wire)
        .collect()
}
