//! The plugins found and the entries refused, and the rule of a plugin's and a kernel's name.

use std::fmt::{self, Display, Formatter};
use std::path::{Path, PathBuf};

use polaroid_core::{Group, Name};

/// The rule of a plugin's, a group's and a kernel's name, as a refusal says it.
pub(crate) const RULE: &str = "it has lower-case letters, digits and `_`, and starts with a letter";

/// The plugins found in plugins directories, and the entries there that are not used.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// The plugins found, in name order; none of them is loaded.
    pub plugins: Vec<Plugin>,
    /// The entries not used, in the order of the directories given and then of their names.
    pub refused: Vec<Refused>,
}

/// A plugin that is found and not loaded: its name, its directory, its library and its groups.
#[derive(Debug, Clone, PartialEq)]
pub struct Plugin {
    pub(crate) name: String,
    pub(crate) directory: PathBuf,
    /// The absolute path of the library, as the text Polars loads it by; none for groups alone.
    pub(crate) library: Option<String>,
    /// The groups, in name order, each read from `<name>.json` in the directory `groups`.
    pub(crate) groups: Vec<(Name, Group)>,
}

/// An entry that is not used as a plugin, and the reason in a sentence whose subject is the entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    /// A plugins directory, a plugin directory, its `groups`, a group file, or a stray library.
    pub path: PathBuf,
    /// The reason the entry is not used.
    pub reason: String,
    /// The plugin it would be or is part of, if it has a plugin name; none for a plugins directory.
    pub plugin: Option<String>,
}

impl Plugin {
    /// Returns the plugin's name, which is the name of its directory.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the plugin directory, as an absolute path.
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Returns the plugin's library, as an absolute path; none for a plugin of groups alone.
    pub fn library(&self) -> Option<&Path> {
        self.library
            .as_deref()
            .map(Path::new)
    }

    /// Returns the plugin's groups, in name order, each by the name of its file.
    pub fn groups(&self) -> &[(Name, Group)] {
        &self.groups
    }
}

impl Display for Refused {
    /// Writes the line of an entry refused: its path, then the reason.
    fn fmt(
        &self,
        f: &mut Formatter,
    ) -> fmt::Result {
        write!(f, "`{}`: {}", self.path.display(), self.reason)
    }
}

/// Returns true if `text` follows `RULE`.
pub(crate) fn is_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_lowercase())
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}
