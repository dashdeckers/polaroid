//! The nodes that are sound so far: no fault, every input wired, and every node they read sound.

use super::flat::Found;
use super::graph::Graph;

/// Returns, by place, whether each node has none of `faults`, every input wired, and sound reads.
pub(super) fn sound(
    graph: &Graph,
    faults: &[&Found],
) -> Vec<bool> {
    let mut sound = vec![false; graph.reads.len()];
    for &at in &graph.order {
        let reads = graph
            .reads
            .get(at)
            .into_iter()
            .flatten();
        let is_sound = !faults
            .iter()
            .any(|found| found.contains_key(&at))
            && !graph
                .open
                .contains(&at)
            && reads
                .copied()
                .all(|read| sound.get(read) == Some(&true));
        if let Some(place) = sound.get_mut(at) {
            *place = is_sound;
        }
    }
    sound
}
