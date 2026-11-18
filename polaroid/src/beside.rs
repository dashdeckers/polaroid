//! The plugins beside a pipeline file: which load by themselves, and the one a command names.

use std::path::Path;

use polaroid_library::{Found, Plugin, Refused};
use polaroid_trust::User;

use crate::print::{self, Status};

/// The reason of a plugin beside the pipeline file that may not load.
pub const NOT_ALLOWED: &str = "is beside the pipeline file and not allowed: a person allows it \
                               with `polaroid allow`, or for one command with `--allow`";

/// Checks whether the plugin in `directory` loads by itself: it is the user's or the program's.
pub fn trusted(
    user: &User,
    directory: &Path,
) -> bool {
    directory
        .parent()
        .is_some_and(|plugins| user.trusted(plugins))
}

/// Returns the plugin `name` beside the file `file`, or prints why there is none and the status.
pub fn beside<'a>(
    user: &User,
    found: &'a Found,
    name: &str,
    file: &Path,
) -> Result<&'a Plugin, Status> {
    let beside: Vec<&Plugin> = found
        .plugins
        .iter()
        .filter(|plugin| !trusted(user, plugin.directory()))
        .collect();
    if let Some(plugin) = beside
        .iter()
        .find(|plugin| plugin.name() == name)
    {
        return Ok(plugin);
    }
    if found
        .groups
        .contains_key(name)
        && !found
            .plugins
            .iter()
            .any(|plugin| plugin.name() == name)
    {
        print::err(&format!(
            "the plugin `{name}` has no library to allow: its groups are used without one"
        ));
        return Err(Status::Wrong);
    }
    if let Some(refused) = found
        .refused
        .iter()
        .find(|refused| {
            refused
                .path
                .ends_with(name)
                && !trusted(user, &refused.path)
        })
    {
        print::err(&line(refused));
        return Err(Status::Failed);
    }
    let names: Vec<String> = beside
        .iter()
        .map(|plugin| format!("`{}`", plugin.name()))
        .collect();
    let missing = format!("no plugin `{name}` is beside `{}`", file.display());
    print::err(&match names.is_empty() {
        true => missing,
        false => format!("{missing}; found: {}", names.join(", ")),
    });
    Err(Status::Wrong)
}

/// Returns the refusal of `plugin`, which is beside the pipeline file and may not load.
pub fn not_allowed(plugin: &Plugin) -> Refused {
    Refused {
        path: plugin
            .directory()
            .to_path_buf(),
        reason: NOT_ALLOWED.to_owned(),
        plugin: Some(
            plugin
                .name()
                .to_owned(),
        ),
    }
}

/// Returns the line of an entry refused: its path, then the reason.
pub fn line(refused: &Refused) -> String {
    format!(
        "`{}`: {}",
        refused
            .path
            .display(),
        refused.reason
    )
}
