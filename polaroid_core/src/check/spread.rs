//! Spreading: reading a faulty node makes a node faulty, and an incomplete one incomplete.

use std::collections::HashSet;

use super::flat::Found;
use super::graph::Graph;
use super::why;
use crate::fault::{Fault, Stage};

/// The nodes after spreading, by place: the sound ones, and the reasons of the others.
pub(super) struct Spread {
    pub(super) sound: HashSet<usize>,
    pub(super) faults: Found,
    pub(super) incomplete: Found,
}

/// Spreads `faults` down the order; a faulty read comes before an input that is not wired.
pub(super) fn spread(
    graph: &Graph,
    faults: &[&Found],
) -> Spread {
    let mut spread = Spread {
        sound: HashSet::new(),
        faults: Found::new(),
        incomplete: Found::new(),
    };
    for &at in &graph.order {
        let is_faulty = |at: &usize| {
            faults
                .iter()
                .any(|found| found.contains_key(at))
        };
        if is_faulty(&at) {
            continue;
        }
        let reads = graph
            .reads
            .get(at)
            .map_or(&[][..], Vec::as_slice);
        let faulty = reads
            .iter()
            .find(|(read, _)| {
                is_faulty(read)
                    || spread
                        .faults
                        .contains_key(read)
            });
        let incomplete = reads
            .iter()
            .find(|(read, _)| {
                spread
                    .incomplete
                    .contains_key(read)
            });
        let fault = |why: String| Fault::new(Stage::Graph, why);
        if let Some((_, read)) = faulty {
            spread
                .faults
                .insert(at, fault(why::faulty(&read.written)));
        } else if let Some(input) = graph.open.get(&at) {
            let why = format!("input '{input}' is not wired");
            spread
                .incomplete
                .insert(at, fault(why));
        } else if let Some((read, wire)) = incomplete {
            let above = spread
                .incomplete
                .get(read)
                .map(|fault| fault.why.clone());
            let why = match graph.open.get(read) {
                Some(input) => format!(
                    "waits for '{}', whose input '{input}' is not wired",
                    wire.frame.node
                ),
                // what it reads waits itself, and says for what
                None => above.unwrap_or_default(),
            };
            spread
                .incomplete
                .insert(at, fault(why));
        } else {
            spread
                .sound
                .insert(at);
        }
    }
    spread
}
