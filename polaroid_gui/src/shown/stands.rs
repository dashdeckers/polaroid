//! How a card stands: by the newest collect where it is of the file shown, else by the check.

use polaroid_core::{Fault, State};
use polaroid_work::Found;

use super::Output;
use crate::Told;

/// How a node stands: not known or waiting for a wire, checked or faulty, and ran or failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Unknown,
    Checked,
    Faulty,
    /// A frame it gives was collected of the file as it stands.
    Ran,
    /// A frame it gives could not be collected of the file as it stands.
    Failed,
}

/// Returns how the node that gives `outputs` stands at `revision`, and why where it is not well.
pub(super) fn stands(
    found: Option<&Found>,
    outputs: &[Output],
    told: &Told,
    revision: u64,
) -> (Status, Option<String>) {
    let why = |fault: &Fault| Some(fault.why.clone());
    // a collect of an older file says nothing of the file shown
    let collected = told
        .collected
        .as_ref()
        .filter(|collected| collected.revision == revision);
    let mut gave = outputs
        .iter()
        .filter_map(|output| {
            collected?
                .frames
                .get(
                    output
                        .path
                        .as_ref()?,
                )
        });
    let failed = gave
        .clone()
        .find_map(|gave| gave.as_ref().err());
    match (failed, gave.next(), found.map(|found| &found.state)) {
        (Some(fault), ..) => (Status::Failed, why(fault)),
        (None, Some(_), _) => (Status::Ran, None),
        (None, None, Some(State::Sound)) => (Status::Checked, None),
        (None, None, Some(State::Faulty(fault))) => (Status::Faulty, why(fault)),
        // a node that waits for a wire is not wrong
        (None, None, Some(State::Incomplete(fault))) => (Status::Unknown, why(fault)),
        (None, None, None) => (Status::Unknown, None),
    }
}
