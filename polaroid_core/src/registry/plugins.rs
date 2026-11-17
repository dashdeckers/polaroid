//! The plugins a program found, and their groups, each used by the name `<plugin>.<group>`.

use crate::document::Group;
use crate::id::Name;
use crate::registry::Registry;

impl Registry {
    /// Adds the plugin `name` and its groups, each used as `name.group`; again, it replaces them.
    pub fn plugin(
        &mut self,
        name: &str,
        groups: impl IntoIterator<Item = (Name, Group)>,
    ) {
        let prefix = format!("{name}.");
        self.groups
            .retain(|full, _| {
                !full
                    .as_str()
                    .starts_with(&prefix)
            });
        let named = groups
            .into_iter()
            .map(|(group, nodes)| (Name::from(format!("{prefix}{group}").as_str()), nodes));
        self.groups
            .extend(named);
        self.plugins
            .insert(name.to_owned());
    }

    /// Returns the group of a plugin named `name`, such as `utils.sample`, if it was added.
    pub(crate) fn group(
        &self,
        name: &str,
    ) -> Option<(&Name, &Group)> {
        self.groups
            .get_key_value(name)
    }

    /// Returns every group of every plugin, by its name, in the order they were added.
    pub(crate) fn groups(&self) -> impl Iterator<Item = (&Name, &Group)> {
        self.groups.iter()
    }

    /// Checks whether a plugin called `name` was added, with groups or without.
    pub(crate) fn has_plugin(
        &self,
        name: &str,
    ) -> bool {
        self.plugins
            .contains(name)
    }
}
