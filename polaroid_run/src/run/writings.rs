//! The writers asked of a run: each a sound node that writes, asked once.

use polaroid_core::{Checked, Fault, NodeId, Pipeline, Stage, State, Writing};

use super::of;

/// Returns the writing of each of `writers`, refusing one asked twice or one that writes nothing.
pub(super) fn writings<'a>(
    pipeline: &'a Pipeline,
    writers: &[NodeId],
) -> Result<Vec<Writing<'a>>, Fault> {
    writers
        .iter()
        .enumerate()
        .map(|(at, id)| {
            let twice = writers
                .iter()
                .take(at)
                .any(|earlier| earlier == id);
            let writing = pipeline
                .writes()
                .find(|writing| &writing.frame.node == id);
            match (twice, writing) {
                (false, Some(writing)) => Ok(writing),
                (true, _) => Err(of(id, Fault::new(Stage::Run, "is asked to write twice"))),
                (false, None) => Err(of(id, Fault::new(Stage::Run, nothing(pipeline, id)))),
            }
        })
        .collect()
}

/// Returns why the node `id` writes nothing: missing, faulty, incomplete, not enabled or no writer.
fn nothing(
    pipeline: &Pipeline,
    id: &NodeId,
) -> String {
    let why = match pipeline.node(id) {
        None => "there is no such node",
        Some(Checked {
            state: State::Faulty(_),
            ..
        }) => "it is faulty",
        Some(Checked {
            state: State::Incomplete(_),
            ..
        }) => "it is incomplete",
        Some(Checked { enabled: false, .. }) => "it is not enabled",
        Some(_) => "its block does not write",
    };
    format!("writes nothing: {why}")
}
