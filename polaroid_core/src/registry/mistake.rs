//! The mistakes of a block registered wrongly, for which `Registry::new` panics.

use indexmap::IndexMap;
use serde_json::Value;

use super::Entry;
use super::plugins::plugin_and_group;
use super::schema::flattens;
use crate::schema::open;

/// Returns the first mistake in `entry`, given the blocks registered before it.
pub(super) fn mistake(
    entry: &Entry,
    schema: &Value,
    defs: &Value,
    registered: &IndexMap<&str, (Entry, Value)>,
) -> Option<String> {
    let slashed = entry
        .outputs
        .iter()
        .find(|output| output.contains('/'));
    [
        registered
            .contains_key(entry.name)
            .then(|| "the name is taken".to_owned()),
        entry
            .name
            .contains('/')
            .then(|| "its name has a `/`".to_owned()),
        plugin_and_group(entry.name)
            .map(|_| "its name has a `.`, which only a group of a plugin has".to_owned()),
        misnamed("input", entry.inputs),
        misnamed("output", entry.outputs),
        slashed.map(|output| format!("the output `{output}` has a `/`")),
        flattens(open(defs, schema)).then(|| "it flattens a map or an enum".to_owned()),
    ]
    .into_iter()
    .flatten()
    .next()
}

/// Returns a reason if a port of one `kind` has no name, or has the name of another.
fn misnamed(
    kind: &str,
    ports: &[&str],
) -> Option<String> {
    ports
        .iter()
        .enumerate()
        .find_map(|(i, port)| match port.is_empty() {
            true => Some(format!("one of its {kind}s has no name")),
            false => ports
                .iter()
                .take(i)
                .any(|before| before == port)
                .then(|| format!("two of its {kind}s are called `{port}`")),
        })
}
