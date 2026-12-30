//! How a card stands: by what was collected of the file shown, else by the check.

use polaroid_core::{Fault, NodeId, State};
use polaroid_work::Found;

use super::{Given, Output};

/// How a node stands: not known or waiting for a wire, checked or faulty, and ran or failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Unknown,
    Checked,
    Faulty,
    /// It ran for the file as it stands: it gave a frame, it wrote, or one that ran reads it.
    Ran,
    /// It failed, or a frame it gives did not come because a node above it failed.
    Failed,
}

/// Returns how the node at `path`, which gives `outputs`, stands, and why where it is not well:
/// a card of a group is faulty by a node `inside` it as well.
pub(super) fn stands(
    found: Option<&Found>,
    inside: Option<String>,
    path: Option<&NodeId>,
    outputs: &[Output],
    given: &Given,
) -> (Status, Option<String>) {
    let why = |fault: &Fault| Some(fault.why.clone());
    // a collect of an older file says nothing of the file shown
    let collected = given
        .told
        .of(given.revision);
    let failed = outputs
        .iter()
        .find_map(|output| {
            let gave = collected?
                .frames
                .get(
                    output
                        .path
                        .as_ref()?,
                )?;
            gave.as_ref().err()
        });
    let failed = failed.or_else(|| {
        let (path, collected) = (path?, collected?);
        let under = format!("{path}/");
        // a failure is of the node that failed and of the group cards it is in
        let is_here = |fault: &&Fault| {
            fault
                .node
                .as_ref()
                .is_some_and(|node| format!("{node}/").starts_with(&under))
        };
        let gave = collected
            .frames
            .values()
            .filter_map(|gave| gave.as_ref().err());
        // of several inside one card, always the same
        gave.chain(
            collected
                .written
                .as_ref()
                .err(),
        )
        .filter(is_here)
        .min_by_key(|fault| fault.node.as_ref())
    });
    let ran = given.ran;
    let is_run = path.is_some_and(|path| ran.contains(path));
    match (failed, is_run, found.map(|found| &found.state)) {
        (Some(fault), ..) if fault.node.as_ref() == path => (Status::Failed, why(fault)),
        // of a node elsewhere, the fault says which
        (Some(fault), ..) => (Status::Failed, Some(fault.to_string())),
        (None, _, Some(State::Faulty(fault))) => (Status::Faulty, why(fault)),
        _ if inside.is_some() => (Status::Faulty, inside),
        (None, true, _) => (Status::Ran, None),
        (None, false, Some(State::Sound)) => (Status::Checked, None),
        // a node that waits for a wire is not wrong
        (None, false, Some(State::Incomplete(fault))) => (Status::Unknown, why(fault)),
        (None, false, None) => (Status::Unknown, None),
    }
}
