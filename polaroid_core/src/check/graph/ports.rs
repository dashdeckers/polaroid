//! The inputs and the outputs of each node's block, or why its block is not known.

use crate::check::flat::{Flat, Kind, sees};
use crate::document::Document;
use crate::registry::{Registry, plugin_and_group};

/// The names of a block's inputs and of its outputs.
pub(super) type Ports = (&'static [&'static str], &'static [&'static str]);

/// Returns the inputs and the outputs of the block of `node`; a use has none of its own.
pub(super) fn ports(
    node: &Flat,
    document: &Document,
    registry: &Registry,
) -> Result<Ports, String> {
    let block = node
        .stored
        .block
        .as_str();
    match node.kind {
        Kind::Use(..) => Ok((&[], &[])),
        Kind::Block => registry
            .ports(block)
            .ok_or_else(|| unknown(sees(document, node.in_plugin), registry, block)),
    }
}

/// Returns the reason for a block that the registry does not know, nor a group of a plugin.
fn unknown(
    document: &Document,
    registry: &Registry,
    block: &str,
) -> String {
    if let Some((plugin, group)) = plugin_and_group(block) {
        return match registry.has_plugin(plugin) {
            true => format!("the plugin `{plugin}` has no group `{group}`"),
            false => format!("no plugin is called `{plugin}`"),
        };
    }
    let named = if document
        .expressions
        .contains_key(block)
    {
        ": it is an expression"
    } else if document
        .values
        .contains_key(block)
    {
        ": it is a value"
    } else {
        ""
    };
    format!("no block or group is called `{block}`{named}")
}
