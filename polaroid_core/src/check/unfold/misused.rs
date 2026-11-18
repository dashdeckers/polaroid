//! The use of a group refused at unfolding, and why.

use super::Unfolded;
use crate::check::flat::whole;
use crate::check::why::too_many;
use crate::document::{Group, Node};
use crate::id::Name;
use crate::names::circle;

impl Unfolded<'_> {
    /// Returns why a use of `name` is refused: its group refused whole, a wire too many, a circle.
    pub(super) fn misused(
        &self,
        name: &Name,
        group: &Group,
        node: &Node,
    ) -> Option<String> {
        let takes = group
            .nodes
            .iter()
            .filter(|inner| inner.block == "input")
            .count();
        let given = node.inputs.len();
        let on_way = self
            .way
            .iter()
            .skip_while(|on| **on != name);
        let circle = self
            .way
            .contains(&name)
            .then(|| circle(on_way.chain([&name])));
        let refused = whole(name, group).map(|why| format!("`{name}`: {why}"));
        refused
            .or_else(|| (given > takes).then(|| too_many(name.as_str(), takes, given)))
            .or(circle)
    }
}
