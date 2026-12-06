//! A list of the sidebar: what it lists of the file, and how it is drawn.

use iced::widget::{column, container, text};
use iced::{Element, Fill, Widget};
use polaroid_core::names::holes_in;
use polaroid_core::{Document, Name};
use polaroid_iced::Help;
use polaroid_iced::theme::{self, size, spacing};

use super::Message;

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

    /// Returns its title, and what Help says of it.
    fn says(self) -> (&'static str, &'static str) {
        match self {
            List::Expressions => (
                "Expressions",
                "The expressions of the file by name, for cards and other expressions to name.",
            ),
            List::Functions => (
                "Functions",
                "The expressions that have a hole, which takes what a call of them gives it.",
            ),
            List::Values => (
                "Values",
                "The values of the file by name: a number, a text, a flag, a list or a table, \
                 for expressions and cards to name.",
            ),
            List::Groups => (
                "Groups",
                "The groups of nodes of the file, each used by the cards that stand for it.",
            ),
        }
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

/// Checks whether `name` has every word of `query`, in either case.
pub fn finds(
    query: &str,
    name: &str,
) -> bool {
    let name = name.to_lowercase();
    query
        .split_whitespace()
        .all(|word| name.contains(&word.to_lowercase()))
}

/// Returns `list` of `document`: its title, and under it each name that `query` finds.
pub fn view<'a>(
    list: List,
    document: &'a Document,
    query: &str,
    help: Help,
) -> Element<'a, Message> {
    let (title, says) = list.says();
    let title = help.of(text(title).size(size::HEADING), says);
    let names = list
        .names(document)
        .into_iter()
        .filter(|name| finds(query, name.as_str()))
        .map(|name| {
            container(text(name.as_str()).size(size::TEXT))
                .padding([spacing::XS, spacing::S])
                .width(Fill)
                .style(theme::container::section)
                .boxed()
        });
    column![
        title,
        column(names).spacing(spacing::XS)
    ]
    .spacing(spacing::XS)
    .width(Fill)
    .boxed()
}
