//! The reasons that the steps of `check` give: a wired `input`, a missing node, too many wires, a
//! faulty read.

use crate::document::Node;
use crate::id::FrameId;

/// Returns why an `input` node is refused when the file gives it a wire; only its use may.
pub(super) fn wired(node: &Node) -> Option<String> {
    let given = node
        .inputs
        .iter()
        .flatten()
        .count();
    match given {
        0 => None,
        1 => Some("an `input` is wired by its use, and 1 wire is given".to_owned()),
        n => Some(format!(
            "an `input` is wired by its use, and {n} wires are given"
        )),
    }
}

/// Returns why a node is refused for reading `wire`, whose node is not there.
pub(super) fn no_node(wire: &FrameId) -> String {
    format!("reads '{wire}', and there is no node '{}'", wire.node)
}

/// Returns why `block` is refused for having more wires than its `takes` inputs.
pub(super) fn too_many(
    block: &str,
    takes: usize,
    given: usize,
) -> String {
    let inputs = match takes {
        1 => "input",
        _ => "inputs",
    };
    format!("`{block}` takes {takes} {inputs}, and {given} are given")
}

/// Returns why a node is faulty for reading `frame`, whose node is faulty.
pub(super) fn faulty(frame: &FrameId) -> String {
    format!("reads '{frame}', which is faulty")
}
