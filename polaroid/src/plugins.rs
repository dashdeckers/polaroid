//! The plugins of a pipeline file: which load, which are not allowed, their groups, and the JSON.

use std::path::Path;

use polaroid_core::{Kernels, Registry};
use polaroid_library::{Found, Loaded, Plugin, Refused, find, kernels};
use polaroid_trust::{Allowed, User};
use serde_json::{Value, json};

use crate::beside::{NOT_ALLOWED, beside, line, not_allowed, trusted};
use crate::opened::{directory, loaded};
use crate::print::{self, Status};

/// The plugins found, the load of each, and the line that says `allowed.json` does not read.
pub struct Plugins {
    found: Found,
    loads: Vec<Result<Loaded, Refused>>,
    unread: Option<String>,
}

impl Plugins {
    /// Finds the plugins of `file` and loads each that may, deciding right before its load.
    pub fn loaded(
        user: &User,
        file: Option<&Path>,
        allow: &[String],
    ) -> Result<Plugins, Status> {
        let found = find(&user.plugins(file.map(directory)));
        for name in allow {
            beside(user, &found, name, file.unwrap_or(Path::new("")))?;
        }
        let allowed = user.allowed();
        let loads = found
            .plugins
            .iter()
            .map(|plugin| match may_load(user, &allowed, allow, plugin) {
                true => plugin.load(),
                false => Err(not_allowed(plugin)),
            })
            .collect();
        let unread = allowed
            .err()
            .map(|why| {
                format!(
                    "{why}; no plugin beside a pipeline is allowed until it is fixed or deleted"
                )
            });
        Ok(Plugins {
            found,
            loads,
            unread,
        })
    }

    /// Returns the kernel table of the plugins loaded, with why each other plugin is not.
    pub fn kernels(&self) -> Kernels {
        kernels(&self.found, &self.loads)
    }

    /// Adds every plugin found to `registry` with its groups, which are used with no load.
    pub fn register(
        &self,
        registry: &mut Registry,
    ) {
        for (plugin, groups) in &self.found.groups {
            registry.plugin(
                plugin,
                groups
                    .iter()
                    .cloned(),
            );
        }
    }

    /// Returns a line for a person for each plugin not loaded and each entry refused.
    pub fn lines(&self) -> Vec<String> {
        let refused = self
            .loads
            .iter()
            .filter_map(|load| load.as_ref().err())
            .chain(&self.found.refused)
            .map(line);
        self.unread
            .clone()
            .into_iter()
            .chain(refused)
            .collect()
    }

    /// Returns the plugins as JSON: each found with its state and groups, then each entry refused.
    fn json(&self) -> Value {
        let plugins = self
            .found
            .plugins
            .iter()
            .zip(&self.loads)
            .map(|(plugin, load)| {
                let mut entry = match load {
                    Ok(_) => json!({ "name": plugin.name(), "path": shown(plugin.directory()),
                        "state": "loaded" }),
                    Err(refused) => refusal(refused),
                };
                if let (Some(entry), Some(groups)) =
                    (entry.as_object_mut(), self.groups(plugin.name()))
                {
                    entry.insert("groups".into(), groups);
                }
                entry
            });
        let alone = self
            .found
            .groups
            .keys()
            .filter(|name| !self.found.plugins.iter().any(|plugin| plugin.name() == *name))
            .map(|name| json!({ "name": name, "state": "groups alone", "groups": self.groups(name) }));
        Value::Array(
            plugins
                .chain(alone)
                .chain(
                    self.found
                        .refused
                        .iter()
                        .map(refusal),
                )
                .collect(),
        )
    }

    /// Returns the names of the groups of the plugin `name`, none if it has no group.
    fn groups(
        &self,
        name: &str,
    ) -> Option<Value> {
        let names: Vec<&str> = self
            .found
            .groups
            .get(name)?
            .iter()
            .map(|(group, _)| group.as_str())
            .collect();
        (!names.is_empty()).then(|| json!(names))
    }
}

/// Checks whether `plugin` may load: it is trusted, named by `--allow`, or allowed and unchanged.
fn may_load(
    user: &User,
    allowed: &Result<Allowed, String>,
    allow: &[String],
    plugin: &Plugin,
) -> bool {
    trusted(user, plugin.directory())
        || allow
            .iter()
            .any(|name| name == plugin.name())
        || allowed
            .as_ref()
            .is_ok_and(|allowed| allowed.allows(plugin.library()))
}

/// Prints the plugins for `file`, or for the user and the program, as JSON, and returns the status.
pub fn plugins(
    file: Option<&Path>,
    user: &User,
) -> Status {
    if let Some(Err(status)) = file.map(loaded) {
        return status;
    }
    let plugins = match Plugins::loaded(user, file, &[]) {
        Ok(plugins) => plugins,
        Err(status) => return status,
    };
    if let Some(line) = &plugins.unread {
        print::err(line);
    }
    print::out(
        &plugins
            .json()
            .to_string(),
    )
}

/// Returns an entry refused as JSON, with the plugin it would be, if any.
fn refusal(refused: &Refused) -> Value {
    let state = match refused.reason == NOT_ALLOWED {
        true => "not allowed",
        false => "refused",
    };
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
