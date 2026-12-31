//! The plugins of a pipeline file by the rule of trust: found, each decided right before its load.

use std::path::Path;

use polaroid_core::{Kernels, Registry};
use polaroid_trust::{Allowed, User};

use crate::beside::{Unallowable, beside, directory, not_allowed, trusted};
use crate::find::find;
use crate::kernels::kernels;
use crate::load::Loaded;
use crate::plugin::{Plugin, Refused};

/// What the rule of trust and the load made of a plugin found.
pub enum Load {
    Loaded(Loaded),
    /// It waits for a person to allow it, with the reason its calls give.
    Waits(Refused),
    Refused(Refused),
}

impl Load {
    /// Returns why the plugin is not loaded, or none if it is.
    pub(crate) fn refusal(&self) -> Option<&Refused> {
        match self {
            Load::Loaded(_) => None,
            Load::Waits(refused) | Load::Refused(refused) => Some(refused),
        }
    }
}

/// The plugins of a pipeline file: each found with its load, and the kernels they make.
pub struct Plugins {
    /// The plugins found, in name order, each with its load.
    pub plugins: Vec<(Plugin, Load)>,
    /// The entries refused when found, in the order `find` gives them.
    pub refused: Vec<Refused>,
    /// The line that says `allowed.json` does not read, so that no plugin beside the file loads.
    pub unread: Option<String>,
    /// The table of kernels of the plugins loaded, with why each other plugin is not.
    pub kernels: Kernels,
}

impl Plugins {
    /// Returns a line for a person for each plugin not loaded and each entry refused.
    pub fn lines(&self) -> Vec<String> {
        let refused = self
            .plugins
            .iter()
            .filter_map(|(_, load)| load.refusal())
            .chain(&self.refused)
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
    let found = find(&user.plugins(file.map(directory)));
    for name in allow {
        beside(user, &found, name, file.unwrap_or(Path::new("")))?;
    }
    let allowed = user.allowed();
    let mut plugins = Vec::new();
    for plugin in found.plugins {
        registry.plugin(
            plugin.name(),
            plugin
                .groups()
                .iter()
                .cloned(),
        );
        let load = match may_load(user, &allowed, allow, &plugin) {
            true => plugin
                .load()
                .map_or_else(Load::Refused, Load::Loaded),
            false => Load::Waits(not_allowed(&plugin)),
        };
        plugins.push((plugin, load));
    }
    let unread = allowed
        .err()
        .map(|why| {
            format!("{why}; no plugin beside a pipeline is allowed until it is fixed or deleted")
        });
    Ok(Plugins {
        kernels: kernels(&plugins, &found.refused),
        plugins,
        refused: found.refused,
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
