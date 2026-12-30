//! How a card stands: by what was collected of the file shown, else by the check.

use polaroid_core::{Fault, NodeId, Pointer, Stage, State, names};
use polaroid_work::Found;
use serde_json::Value;

use super::{Given, Output};

/// How a node stands: not known or waiting for a wire or a value, checked or faulty, and ran or
/// failed.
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

/// Returns how the node at `path` with `args`, which gives `outputs`, stands, and why where it is
/// not well: a card is faulty by what is `inside` it as well, a node of its group or its Typst.
pub(super) fn stands(
    found: Option<&Found>,
    inside: Option<String>,
    path: Option<&NodeId>,
    args: &Value,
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
    // what a person has not filled in yet is no mistake; what a name leads to is not of these args
    let is_empty = |fault: &Fault| {
        let at = fault
            .at
            .as_ref()
            .map_or("", Pointer::as_str);
        let above = at
            .rsplit_once('/')
            .and_then(|(above, _)| args.pointer(above));
        let is_left_out = above.is_some_and(|above| names::name(above).is_none());
        fault.stage == Stage::Args
            && args
                .pointer(at)
                .map_or(is_left_out, Value::is_null)
    };
    let methods = &given.told.methods;
    // an empty place of a call is named as its chain shows it, by the call and the argument
    let needs = |fault: &Fault| {
        let at = fault
            .at
            .as_ref()?
            .as_str();
        at.rmatch_indices('/')
            .find_map(|(cut, _)| {
                let (above, slot) = at.split_at(cut);
                let method = methods.read(args.pointer(above)?)?;
                if method.receiver == Some(slot.into()) {
                    return Some(format!("`{method}` needs what it is called on"));
                }
                let mut slots = method
                    .inputs
                    .iter()
                    .chain(&method.options);
                let arg = slots.find(|arg| match arg.is_variadic {
                    true => slot.starts_with(arg.at.as_str()),
                    false => slot == arg.at.as_str(),
                })?;
                Some(format!("`{method}` needs its `{}`", arg.name))
            })
    };
    let ran = given.ran;
    let is_run = path.is_some_and(|path| ran.contains(path));
    match (failed, is_run, found.map(|found| &found.state)) {
        (Some(fault), ..) if fault.node.as_ref() == path => (Status::Failed, why(fault)),
        // of a node elsewhere, the fault says which
        (Some(fault), ..) => (Status::Failed, Some(fault.to_string())),
        (None, _, Some(State::Faulty(fault))) if is_empty(fault) => {
            (Status::Unknown, needs(fault).or_else(|| why(fault)))
        }
        (None, _, Some(State::Faulty(fault))) => (Status::Faulty, why(fault)),
        _ if inside.is_some() => (Status::Faulty, inside),
        (None, true, _) => (Status::Ran, None),
        (None, false, Some(State::Sound)) => (Status::Checked, None),
        // a node that waits for a wire is not wrong
        (None, false, Some(State::Incomplete(fault))) => (Status::Unknown, why(fault)),
        (None, false, None) => (Status::Unknown, None),
    }
}
