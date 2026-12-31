//! The plugins of a pipeline file as the command line says them: the JSON, and the status.

use std::path::Path;

use polaroid_core::Registry;
use polaroid_library::{Load, Plugin, Plugins, Refused, Unallowable};
use polaroid_trust::User;
use serde_json::{Value, json};

use crate::opened::loaded;
use crate::print::{self, Status};

/// Prints why a name to allow cannot be allowed, and returns 2 for a mistake, else 3.
pub fn said(unallowable: Unallowable) -> Status {
    print::err(&unallowable.to_string());
    match unallowable {
        Unallowable::Mistake(_) => Status::Wrong,
        Unallowable::Refused(_) => Status::Failed,
    }
}

/// Prints the plugins for `file`, or for the user and the program, as JSON, and returns the status.
pub fn plugins(
    file: Option<&Path>,
    registry: &mut Registry,
    user: &User,
) -> Status {
    if let Some(Err(status)) = file.map(loaded) {
        return status;
    }
    let plugins = match polaroid_library::plugins(user, file, &[], registry) {
        Ok(plugins) => plugins,
        Err(unallowable) => return said(unallowable),
    };
    if let Some(line) = &plugins.unread {
        print::err(line);
    }
    print::out(&json(&plugins).to_string())
}

/// Returns the plugins as JSON: each found with its state and groups, then each entry refused.
fn json(plugins: &Plugins) -> Value {
    let found = plugins
        .plugins
        .iter()
        .map(|(plugin, load)| {
            let mut entry = match load {
                Load::Loaded(_) => {
                    json!({ "name": plugin.name(), "path": shown(plugin.directory()),
                    "state": plugin.library().map_or("no library", |_| "loaded") })
                }
                Load::Waits(refused) => refusal(refused, "not allowed"),
                Load::Refused(refused) => refusal(refused, "refused"),
            };
            if let (Some(entry), Some(groups)) = (entry.as_object_mut(), groups(plugin)) {
                entry.insert("groups".into(), groups);
            }
            entry
        });
    Value::Array(
        found
            .chain(
                plugins
                    .refused
                    .iter()
                    .map(|refused| refusal(refused, "refused")),
            )
            .collect(),
    )
}

/// Returns the names of the groups of `plugin`, none if it has no group.
fn groups(plugin: &Plugin) -> Option<Value> {
    let names: Vec<&str> = plugin
        .groups()
        .iter()
        .map(|(group, _)| group.as_str())
        .collect();
    (!names.is_empty()).then(|| json!(names))
}

/// Returns an entry refused as JSON, with the plugin it would be, if any, and its `state`.
fn refusal(
    refused: &Refused,
    state: &str,
) -> Value {
    json!({
        "name": refused.plugin,
        "path": shown(&refused.path),
        "state": state,
        "reason": refused.reason,
    })
}

/// Returns `path` as text, for JSON.
fn shown(path: &Path) -> String {
    path.display()
        .to_string()
}
