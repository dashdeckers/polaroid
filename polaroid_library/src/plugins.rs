//! The plugins of a pipeline file by the rule of trust: found, each decided right before its load.

use std::path::Path;

use polaroid_core::{Kernels, Registry};
use polaroid_trust::{Allowed, User};

use crate::beside::{Unallowable, beside, not_allowed, trusted};
use crate::find::find;
use crate::kernels::kernels;
use crate::load::Loaded;
use crate::plugin::{Found, Plugin, Refused};

/// The plugins of a pipeline file: each found, its load or why not, and the kernels they make.
pub struct Plugins {
    /// The plugins found, in name order, and the entries refused.
    pub found: Found,
    /// Whether each plugin found waits for a person to allow it, in its order.
    pub waits: Vec<bool>,
    /// The load of each plugin found, in its order; one that waits is refused with why.
    pub loads: Vec<Result<Loaded, Refused>>,
    /// The line that says `allowed.json` does not read, so that no plugin beside the file loads.
    pub unread: Option<String>,
    /// The table of kernels of the plugins loaded, with why each other plugin is not.
    pub kernels: Kernels,
}

impl Plugins {
    /// Returns a line for a person for each plugin not loaded and each entry refused.
    pub fn lines(&self) -> Vec<String> {
        let refused = self
            .loads
            .iter()
            .filter_map(|load| load.as_ref().err())
            .chain(&self.found.refused)
            .map(Refused::to_string);
        self.unread
            .clone()
            .into_iter()
            .chain(refused)
            .collect()
    }
}

/// Finds the plugins of `file`, adds them to `registry`, and decides each right before its load.
pub fn plugins(
    user: &User,
    file: Option<&Path>,
    allow: &[String],
    registry: &mut Registry,
) -> Result<Plugins, Unallowable> {
    let directory = file.map(|file| {
        file.parent()
            .unwrap_or(Path::new(""))
    });
    let found = find(&user.plugins(directory));
    for name in allow {
        beside(user, &found, name, file.unwrap_or(Path::new("")))?;
    }
    let allowed = user.allowed();
    let (waits, loads): (Vec<bool>, Vec<_>) = found
        .plugins
        .iter()
        .map(|plugin| match may_load(user, &allowed, allow, plugin) {
            true => (false, plugin.load()),
            false => (true, Err(not_allowed(plugin))),
        })
        .unzip();
    for plugin in &found.plugins {
        registry.plugin(
            plugin.name(),
            plugin
                .groups()
                .iter()
                .cloned(),
        );
    }
    let unread = allowed
        .err()
        .map(|why| {
            format!("{why}; no plugin beside a pipeline is allowed until it is fixed or deleted")
        });
    Ok(Plugins {
        kernels: kernels(&found, &loads),
        found,
        waits,
        loads,
        unread,
    })
}

/// Checks whether `plugin` may load: trusted, named in `allow`, or its library none or allowed.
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
        || plugin
            .library()
            .is_none_or(|library| {
                allowed
                    .as_ref()
                    .is_ok_and(|allowed| allowed.allows(library))
            })
}
