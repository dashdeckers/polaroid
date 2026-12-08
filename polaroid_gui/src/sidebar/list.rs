//! A list of the sidebar: what it lists of the file, and the edits of its entries.

use polaroid_core::names::holes_in;
use polaroid_core::{Document, Name, Pointer};
use polaroid_edit::{Edit, Place, Root};
use serde_json::Value;

/// A list of the sidebar, in the order they stand in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List {
    Expressions,
    /// The expressions that have a hole, which takes what a call of them gives it.
    Functions,
    Values,
    Groups,
}

impl List {
    pub const ALL: [List; 4] = [
        List::Expressions,
        List::Functions,
        List::Values,
        List::Groups,
    ];

    /// Returns its title, the field of the file it lists, what its `+` names, and what it says.
    pub(super) fn line(
        self
    ) -> (
        &'static str,
        &'static str,
        Option<&'static str>,
        &'static str,
    ) {
        match self {
            List::Expressions => (
                "Expressions",
                "expressions",
                Some("expression"),
                "The expressions of the file by name, for cards and other expressions to name.",
            ),
            List::Functions => (
                "Functions",
                "expressions",
                None,
                "The expressions that have a hole, which takes what a call of them gives it.",
            ),
            List::Values => (
                "Values",
                "values",
                Some("value"),
                "The values of the file by name: a number, a text, a flag, a list or a table, \
                 for expressions and cards to name.",
            ),
            List::Groups => (
                "Groups",
                "groups",
                None,
                "The groups of nodes of the file, each used by the cards that stand for it.",
            ),
        }
    }

    /// Returns its title, under which, in small letters, the file keeps that it is by name.
    pub fn title(self) -> &'static str {
        self.line().0
    }

    /// Checks whether `document` keeps that it is listed by name, and not as the file has it.
    pub fn is_sorted(
        self,
        document: &Document,
    ) -> bool {
        let key = self
            .title()
            .to_lowercase();
        !document.ui["sorted"][key].is_null()
    }

    /// Returns what it lists of `document` in the order the sidebar shows it.
    pub fn shown(
        self,
        document: &Document,
    ) -> Vec<&Name> {
        let mut names = self.names(document);
        if self.is_sorted(document) {
            names.sort_by_key(|name| {
                name.as_str()
                    .to_lowercase()
            });
        }
        names
    }

    /// Returns the stem of the name of what its `+` adds; none where it has no `+`.
    pub fn adds(self) -> Option<&'static str> {
        self.line().2
    }

    /// Returns where the entry `name` of it lies in the file.
    pub fn at(
        self,
        name: &Name,
    ) -> Place {
        let at = Pointer::from("")
            .join(self.line().1)
            .join(name.as_str());
        Place {
            root: Root::File,
            at,
        }
    }

    /// Returns the edit that puts `value` under `name` in its field of the file, or takes it out.
    pub fn put(
        self,
        name: &Name,
        value: Option<Value>,
    ) -> Edit {
        Edit::Put(self.at(name), value)
    }

    /// Returns what it lists of `document` in the order of the file, but what no person named.
    pub fn names(
        self,
        document: &Document,
    ) -> Vec<&Name> {
        let is_holed = |name: &&Name| {
            let holed = document
                .expressions
                .get(*name)
                .is_some_and(|body| {
                    holes_in(body)
                        .next()
                        .is_some()
                });
            holed == (self == List::Functions)
        };
        let is_named = |name: &&Name| {
            !document.ui["unnamed"]
                .as_array()
                .is_some_and(|unnamed| unnamed.contains(&name.as_str().into()))
        };
        let names: Vec<&Name> = match self {
            List::Expressions | List::Functions => document
                .expressions
                .keys()
                .filter(is_holed)
                .collect(),
            List::Values => document
                .values
                .keys()
                .collect(),
            List::Groups => document
                .groups
                .keys()
                .collect(),
        };
        names
            .into_iter()
            .filter(is_named)
            .collect()
    }
}

/// Returns where `name` stands among the expressions, the values or the groups of `document`.
pub fn place(
    document: &Document,
    name: &Name,
) -> Option<usize> {
    let expression = document
        .expressions
        .get_index_of(name);
    let value = || {
        document
            .values
            .get_index_of(name)
    };
    let group = || {
        document
            .groups
            .get_index_of(name)
    };
    expression
        .or_else(value)
        .or_else(group)
}
