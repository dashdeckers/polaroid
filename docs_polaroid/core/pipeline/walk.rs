//! Walks of the graph: what nodes read however far up, and what reads them however far down.

use std::collections::BTreeSet;

use polaroid_core::NodeId;

use super::{Result, example};

/// Returns the paths of `ids`, apart by spaces.
fn paths(ids: BTreeSet<NodeId>) -> String {
    let paths: Vec<&str> = ids
        .iter()
        .map(NodeId::as_str)
        .collect();
    paths.join(" ")
}

#[test]
fn up_and_down_stream_hold_the_ids_given_and_cross_a_use() -> Result {
    let pipeline = example()?;
    assert_eq!(
        paths(pipeline.upstream(&["top".into()])),
        "left/keep left/rows left/written rows split top"
    );
    assert_eq!(
        paths(pipeline.downstream(&["split".into()])),
        "left/keep left/rows left/written split top"
    );
    // a use reads nothing and nothing reads it, and an id that is no node is left out
    assert_eq!(
        paths(pipeline.upstream(&["left".into(), "nope".into()])),
        "left"
    );
    Ok(())
}
