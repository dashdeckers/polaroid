//! The plugins of a pipeline file: which load, which wait for a person, and `plugins`' JSON.

use std::path::Path;

use polaroid_core::Kernels;
use polaroid_library::{Found, Loaded, Plugin, Refused, find, kernels};
use polaroid_trust::User;
use serde_json::{Value, json};

use crate::beside::{beside, directory, how, missing, waiting};
use crate::opened;
use crate::print::{self, Status};

/// The plugins found, whether each waits to be allowed, its load, and why none is allowed.
pub struct Plugins {
    found: Found,
    waits: Vec<bool>,
    loads: Vec<Result<Loaded, Refused>>,
    unread: Option<String>,
    file: String,
}

impl Plugins {
    /// Finds the plugins of `file` and loads those that may; refuses `allow` naming none beside.
    pub fn loaded(
        user: &User,
        file: Option<&Path>,
        allow: &[String],
    ) -> Result<Plugins, String> {
        let shown = file.map_or(String::new(), |file| {
            file.display()
                .to_string()
        });
        let found = find(&user.plugins(file.map(directory)));
        let beside = beside(user, &found);
        if let Some(name) = allow
            .iter()
            .find(|name| !beside.contains(&name.as_str()))
        {
            return Err(missing(name, &shown, &beside));
        }
        let allowed = user.allowed();
        let waits: Vec<bool> = found
            .plugins
            .iter()
            .map(|plugin| {
                let named = allow
                    .iter()
                    .any(|name| name == plugin.name());
                let remembered = allowed
                    .as_ref()
                    .is_ok_and(|allowed| allowed.allows(plugin.library()));
                beside.contains(&plugin.name()) && !named && !remembered
            })
            .collect();
        let loads = found
            .plugins
            .iter()
            .zip(&waits)
            .map(|(plugin, waits)| match waits {
                true => Err(waiting(plugin, &shown)),
                false => plugin.load(),
            })
            .collect();
        Ok(Plugins {
            found,
            waits,
            loads,
            unread: allowed.err(),
            file: shown,
        })
    }

    /// Returns the kernel table of the plugins loaded, with why each other plugin is not.
    pub fn kernels(&self) -> Kernels {
        kernels(&self.found, &self.loads)
    }

    /// Returns a line for a person for each plugin not loaded and each entry refused.
    pub fn lines(&self) -> Vec<String> {
        let loads = self
            .each()
            .filter_map(|(plugin, waits, load)| match (waits, load) {
                (true, _) => Some(format!(
                    "the plugin `{}` beside the file is not allowed: {}",
                    plugin.name(),
                    how(&self.file, plugin.name())
                )),
                (false, Err(refused)) => Some(line(refused)),
                (false, Ok(_)) => None,
            });
        let refused = self
            .found
            .refused
            .iter()
            .map(line);
        self.unread()
            .into_iter()
            .chain(loads)
            .chain(refused)
            .collect()
    }

    /// Returns the line that says `allowed.json` does not read, if it does not.
    pub fn unread(&self) -> Option<String> {
        self.unread
            .as_ref()
            .map(|why| {
                format!(
                    "{why}; no plugin beside a pipeline is allowed until it is fixed or deleted"
                )
            })
    }

    /// Returns the plugins as JSON: each found with its state, then each entry refused.
    pub fn json(&self) -> Value {
        let plugins = self
            .each()
            .map(|(plugin, waits, load)| {
                let state = match (waits, load) {
                    (true, _) => "not allowed",
                    (false, Ok(_)) => "loaded",
                    (false, Err(refused)) => return refusal(refused),
                };
                let directory = plugin
                    .directory()
                    .display()
                    .to_string();
                json!({ "name": plugin.name(), "directory": directory, "state": state })
            });
        let refused = self
            .found
            .refused
            .iter()
            .map(refusal);
        Value::Array(
            plugins
                .chain(refused)
                .collect(),
        )
    }

    /// Returns each plugin found, whether it waits to be allowed, and its load.
    fn each(&self) -> impl Iterator<Item = (&Plugin, bool, &Result<Loaded, Refused>)> {
        self.found
            .plugins
            .iter()
            .zip(
                self.waits
                    .iter()
                    .copied(),
            )
            .zip(&self.loads)
            .map(|((plugin, waits), load)| (plugin, waits, load))
    }
}

/// Prints the plugins for `file`, or for the user alone, as JSON, and returns the status.
pub fn plugins(
    file: Option<&Path>,
    user: &Result<User, String>,
) -> Status {
    let plugins = match opened::plugins(file, &[], user) {
        Ok(plugins) => plugins,
        Err(status) => return status,
    };
    if let Some(Err(fault)) = file.map(polaroid_core::Document::load) {
        print::err(&fault.to_string());
        return Status::Faults;
    }
    if let Some(line) = plugins.unread() {
        print::err(&line);
    }
    print::out(
        &plugins
            .json()
            .to_string(),
    )
}

/// Returns the line of an entry refused: its path, then the reason.
fn line(refused: &Refused) -> String {
    format!(
        "`{}`: {}",
        refused
            .path
            .display(),
        refused.reason
    )
}

/// Returns an entry refused as JSON, with the plugin it would be, if any.
fn refusal(refused: &Refused) -> Value {
    json!({
        "name": refused.plugin,
        "path": refused.path.display().to_string(),
        "state": "refused",
        "reason": refused.reason,
    })
}
