//! The plugins beside a pipeline file: which they are, and how a person allows one.

use std::path::Path;

use polaroid_library::{Found, Plugin, Refused};
use polaroid_trust::User;

/// Returns the directory of the pipeline file `file`, the empty one for a bare name.
pub fn directory(file: &Path) -> &Path {
    file.parent()
        .unwrap_or(Path::new(""))
}

/// Returns the names of the plugins found that do not load by themselves: those beside the file.
pub fn beside<'a>(
    user: &User,
    found: &'a Found,
) -> Vec<&'a str> {
    found
        .plugins
        .iter()
        .filter(|plugin| !trusted(user, plugin))
        .map(Plugin::name)
        .collect()
}

/// Checks whether `plugin` loads by itself: it is in the user's or the program's plugins directory.
pub fn trusted(
    user: &User,
    plugin: &Plugin,
) -> bool {
    plugin
        .directory()
        .parent()
        .is_some_and(|plugins| user.trusted(plugins))
}

/// Returns the mistake of naming `name`, which is no plugin beside the file `file`.
pub fn missing(
    name: &str,
    file: &str,
    beside: &[&str],
) -> String {
    let found: Vec<String> = beside
        .iter()
        .map(|name| format!("`{name}`"))
        .collect();
    match found.is_empty() {
        true => format!("no plugin `{name}` is beside `{file}`"),
        false => format!(
            "no plugin `{name}` is beside `{file}`; found: {}",
            found.join(", ")
        ),
    }
}

/// Returns how a person allows the plugin `name` beside the file `file`.
pub fn how(
    file: &str,
    name: &str,
) -> String {
    format!(
        "allow it with `polaroid allow {file} {name}`, or for one command with `--allow {name}`"
    )
}

/// Returns the refusal of `plugin` beside the file `file`, not allowed, which its calls then give.
pub fn waiting(
    plugin: &Plugin,
    file: &str,
) -> Refused {
    let name = plugin.name();
    Refused {
        path: plugin
            .directory()
            .to_path_buf(),
        reason: format!(
            "is beside the pipeline file and not allowed: {}",
            how(file, name)
        ),
        plugin: Some(name.to_owned()),
    }
}
