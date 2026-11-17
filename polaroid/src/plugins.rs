//! The plugins of a pipeline file: which load, which are not allowed, and `plugins`' JSON.

use std::path::Path;

use polaroid_core::Kernels;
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

    /// Returns the plugins as JSON: each found with its state, then each entry refused.
    fn json(&self) -> Value {
        let plugins = self
            .found
            .plugins
            .iter()
            .zip(&self.loads)
            .map(|(plugin, load)| match load {
                Ok(_) => json!({ "name": plugin.name(), "path": shown(plugin.directory()),
                    "state": "loaded" }),
                Err(refused) => refusal(refused),
            });
        Value::Array(
            plugins
                .chain(
                    self.found
                        .refused
                        .iter()
                        .map(refusal),
                )
                .collect(),
        )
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
