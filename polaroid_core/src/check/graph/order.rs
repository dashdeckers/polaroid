//! The order of the nodes: each after the nodes it reads, and those on a loop or below one last.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

use indexmap::IndexSet;

use crate::check::flat::{Flat, Wire};
use crate::id::{FrameId, NodeId};

/// Returns the place and the frame of each read of each node; a wire that names no node is none.
pub(super) fn reads(
    nodes: &[Flat],
    places: &HashMap<&NodeId, usize>,
) -> Vec<Vec<(usize, FrameId)>> {
    nodes
        .iter()
        .map(|node| {
            node.inputs
                .iter()
                .flatten()
                .filter_map(|wire| match wire {
                    Wire::Path(frame) => places
                        .get(&frame.node)
                        .map(|at| (*at, frame.clone())),
                    Wire::Nowhere(_) => None,
                })
                .collect()
        })
        .collect()
}

/// Returns the places of the nodes in order, and the places of the nodes on a loop.
pub(super) fn order(reads: &[Vec<(usize, FrameId)>]) -> (Vec<usize>, HashSet<usize>) {
    let mut readers = vec![Vec::new(); reads.len()];
    for (at, read) in reads
        .iter()
        .enumerate()
    {
        for &(node, _) in read {
            if let Some(readers) = readers.get_mut(node) {
                readers.push(at);
            }
        }
    }
    let mut placed = IndexSet::new();
    place(reads, &readers, &mut placed);
    let on_loop: Vec<usize> = (0..reads.len())
        .filter(|at| !placed.contains(at) && is_on_loop(reads, *at))
        .collect();
    placed.extend(
        on_loop
            .iter()
            .copied(),
    );
    place(reads, &readers, &mut placed);
    (
        placed
            .into_iter()
            .collect(),
        on_loop
            .into_iter()
            .collect(),
    )
}

/// Places the nodes that are free to come, the earliest in the list first, until none is free.
fn place(
    reads: &[Vec<(usize, FrameId)>],
    readers: &[Vec<usize>],
    placed: &mut IndexSet<usize>,
) {
    let mut waits: Vec<usize> = reads
        .iter()
        .map(|read| {
            read.iter()
                .filter(|(node, _)| !placed.contains(node))
                .count()
        })
        .collect();
    let mut free: BinaryHeap<Reverse<usize>> = waits
        .iter()
        .enumerate()
        .filter(|(at, waits)| **waits == 0 && !placed.contains(at))
        .map(|(at, _)| Reverse(at))
        .collect();
    while let Some(Reverse(at)) = free.pop() {
        placed.insert(at);
        for &reader in readers
            .get(at)
            .into_iter()
            .flatten()
        {
            if let Some(waits) = waits.get_mut(reader) {
                *waits -= 1;
                if *waits == 0 && !placed.contains(&reader) {
                    free.push(Reverse(reader));
                }
            }
        }
    }
}

/// Checks whether the node at `at` reads itself, through any number of nodes.
fn is_on_loop(
    reads: &[Vec<(usize, FrameId)>],
    at: usize,
) -> bool {
    let mut seen = HashSet::new();
    let mut todo = vec![at];
    while let Some(next) = todo.pop() {
        for &(read, _) in reads
            .get(next)
            .into_iter()
            .flatten()
        {
            if read == at {
                return true;
            }
            if seen.insert(read) {
                todo.push(read);
            }
        }
    }
    false
}
