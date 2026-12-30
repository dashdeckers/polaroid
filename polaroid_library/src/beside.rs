//! The plugins beside a pipeline file: which load by themselves, and the one a person names.

use std::fmt::{self, Display, Formatter};
use std::path::Path;

use polaroid_trust::User;

use crate::plugin::{Found, Plugin, Refused};

/// The reason of a plugin beside the pipeline file that may not load.
pub(crate) const NOT_ALLOWED: &str = "is beside the pipeline file and not allowed: a person \
                                      allows it by \"load\" under Plugins in the window, or with \
                                      `polaroid allow`, or for one command with `--allow`";

/// The reason a name to allow is no plugin beside the pipeline file whose library can be allowed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unallowable {
    /// A mistake of the person: no plugin of that name is beside the file, or it has no library.
    Mistake(String),
    /// The entry of that name beside the file, which `find` refused.
    Refused(Refused),
}

impl Display for Unallowable {
    /// Writes the line of the mistake, or of the entry refused.
    fn fmt(
        &self,
        f: &mut Formatter,
    ) -> fmt::Result {
        match self {
            Unallowable::Mistake(line) => f.write_str(line),
            Unallowable::Refused(refused) => refused.fmt(f),
        }
    }
}

/// Returns the directory of the pipeline file `file`, the empty one for a bare name.
pub fn directory(file: &Path) -> &Path {
    file.parent()
        .unwrap_or(Path::new(""))
}

/// Checks whether the plugin in `directory` loads by itself: it is the user's or the program's.
pub fn trusted(
    user: &User,
    directory: &Path,
) -> bool {
    directory
        .parent()
        .is_some_and(|plugins| user.trusted(plugins))
}

/// Returns the library of the plugin `name` beside the pipeline file `file`, or why there is none.
pub fn beside<'a>(
    user: &User,
    found: &'a Found,
    name: &str,
    file: &Path,
) -> Result<&'a Path, Unallowable> {
    let beside: Vec<&Plugin> = found
        .plugins
        .iter()
        .filter(|plugin| !trusted(user, plugin.directory()))
        .collect();
    if let Some(plugin) = beside
        .iter()
        .find(|plugin| plugin.name() == name)
    {
        return plugin
            .library()
            .ok_or_else(|| {
                Unallowable::Mistake(format!(
                    "the plugin `{name}` has no library to allow: its groups are used without one"
                ))
            });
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
        return Err(Unallowable::Refused(refused.clone()));
    }
    let names: Vec<String> = beside
        .iter()
        .map(|plugin| format!("`{}`", plugin.name()))
        .collect();
    let missing = format!("no plugin `{name}` is beside `{}`", file.display());
    Err(Unallowable::Mistake(match names.is_empty() {
        true => missing,
        false => format!("{missing}; found: {}", names.join(", ")),
    }))
}

/// Returns the refusal of `plugin`, which is beside the pipeline file and may not load.
pub(crate) fn not_allowed(plugin: &Plugin) -> Refused {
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
