//! The stacks: cards of one block and args that lie at the very same place, drawn as one.

use indexmap::IndexMap;
use polaroid_core::Node;

use super::{Card, Shown};
use crate::Key;

/// Returns for each of `nodes` the number of its kind: two are of one kind where their block
/// and their args are the same, and a note is of no kind.
pub(super) fn kinds(nodes: &[Node]) -> Vec<Option<usize>> {
    let mut firsts: Vec<&Node> = Vec::new();
    let mut kinds = Vec::new();
    for node in nodes.iter() {
        let is_like = |first: &&Node| first.block == node.block && first.args == node.args;
        let kind = firsts
            .iter()
            .position(is_like)
            .unwrap_or(firsts.len());
        // the first node of a kind is what the later ones are held against
        if kind == firsts.len() {
            firsts.push(node);
        }
        kinds.push((node.block != "note").then_some(kind));
    }
    kinds
}

/// Returns the stacks among `cards`: two or more of one kind at the very same place, by the
/// first of them as the nodes stand, which is the card the board knows the stack by. Each is
/// told from the card on top on: the one that was `raised` last, or the first.
pub(super) fn stacks(
    cards: &IndexMap<Key, Card>,
    raised: &[Key],
) -> IndexMap<Key, Vec<Key>> {
    let mut lying: IndexMap<(usize, u32, u32), Vec<Key>> = IndexMap::new();
    for (key, card) in cards {
        let at = card
            .bounds
            .position();
        if let Some(kind) = card.kind {
            lying
                .entry((kind, at.x.to_bits(), at.y.to_bits()))
                .or_default()
                .push(*key);
        }
    }
    let stack = |mut stack: Vec<Key>| {
        let base = *stack.first()?;
        let top = raised
            .iter()
            .rev()
            .find_map(|raised| {
                stack
                    .iter()
                    .position(|key| key == raised)
            });
        stack.rotate_left(top.unwrap_or_default());
        Some((base, stack))
    };
    lying
        .into_values()
        .filter(|stack| stack.len() > 1)
        .filter_map(stack)
        .collect()
}

impl Shown {
    /// Returns the card on top of the stack that the board knows by `key`, or `key` where that
    /// card lies alone.
    pub fn top(
        &self,
        key: Key,
    ) -> Key {
        let stack = self
            .stacks
            .get(&key);
        stack
            .and_then(|stack| stack.first())
            .copied()
            .unwrap_or(key)
    }

    /// Returns the card the board knows the stack of `key` by, or `key` where it lies alone.
    pub fn base(
        &self,
        key: Key,
    ) -> Key {
        let stack = self
            .stacks
            .iter()
            .find(|(_, stack)| stack.contains(&key));
        stack.map_or(key, |(base, _)| *base)
    }
}
