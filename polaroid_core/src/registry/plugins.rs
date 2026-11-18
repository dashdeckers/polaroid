//! The plugins a program found, and their groups, each used by the name `<plugin>.<group>`.

use indexmap::IndexMap;

use crate::document::Group;
use crate::id::Name;
use crate::registry::Registry;

/// Splits a name with a `.`, a group of a plugin such as `utils.sample`, into plugin and group.
pub(crate) fn plugin_and_group(name: &str) -> Option<(&str, &str)> {
    name.split_once('.')
}

impl Registry {
    /// Adds the plugin `name`, a name with no `.`, and its groups; adding it again replaces it.
    pub fn plugin(
        &mut self,
        name: &str,
        groups: impl IntoIterator<Item = (Name, Group)>,
    ) {
        let named = groups
            .into_iter()
            .map(|(group, nodes)| (Name::from(format!("{name}.{group}").as_str()), nodes));
        self.groups
            .insert(name.to_owned(), named.collect());
    }

    /// Returns the group of a plugin named `name`, such as `utils.sample`, if it was added.
    pub(crate) fn group(
        &self,
        name: &str,
    ) -> Option<(&Name, &Group)> {
        let (plugin, _) = plugin_and_group(name)?;
        self.groups
            .get(plugin)?
            .get_key_value(name)
    }

    /// Returns every group of every plugin, by its name, in the order they were added.
    pub(crate) fn groups(&self) -> impl Iterator<Item = (&Name, &Group)> {
        self.groups
            .values()
            .flat_map(IndexMap::iter)
    }

    /// Checks whether a plugin called `name` was added, with groups or without.
    pub(crate) fn has_plugin(
        &self,
        name: &str,
    ) -> bool {
        self.groups
            .contains_key(name)
    }
}
