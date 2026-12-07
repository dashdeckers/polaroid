//! The marks of the glass: what a card bears, the colour of each, and which a file lists.

use iced::Color;
use polaroid_core::Document;
use serde_json::Value;

use crate::Card;
use crate::catalog::{self, CATEGORIES, OTHER};
use crate::tags::{self, Carrier, GREY, PALETTE};

/// What a node is to a Run: what it keeps, where it stops, what it reads and what it writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    /// One of its frames is kept in memory.
    Kept,
    Stopped,
    /// It reads no frame and gives one.
    Source,
    /// It writes.
    Sink,
}

/// What a card bears that the glass rings it by.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mark {
    Tag(String),
    Category(&'static str),
    Role(Role),
}

impl Mark {
    /// Returns its name, and the colour it rings in: a tag's own, and for the rest a fixed hue.
    pub(super) fn line(
        &self,
        ui: &Value,
    ) -> (&str, Color) {
        let hue = |at: usize| {
            let hue = PALETTE
                .get(at % PALETTE.len())
                .copied();
            Color::from_packed_rgb8(hue.unwrap_or_default())
        };
        match self {
            Mark::Tag(tag) => (tag, tags::color(ui, tag)),
            // a category has the hue at its place from the last, where tags take theirs last
            Mark::Category(category) => {
                let at = CATEGORIES
                    .iter()
                    .position(|(name, _)| name == category);
                (category, at.map_or(GREY, |at| hue(PALETTE.len() - 1 - at)))
            }
            Mark::Role(Role::Kept) => ("Kept in memory", hue(2)),
            Mark::Role(Role::Stopped) => ("Stopped", hue(3)),
            Mark::Role(Role::Source) => ("Source", hue(0)),
            Mark::Role(Role::Sink) => ("Sink", hue(1)),
        }
    }

    /// Checks whether `card` of `document` bears it.
    pub(super) fn is_on(
        &self,
        card: &Card,
        document: &Document,
    ) -> bool {
        match self {
            // a tag is borne by the node that carries it, and by one that uses a name that does
            Mark::Tag(tag) => {
                let own = Carrier::Node(card.spot.clone()).tags(document);
                own.contains(&tag.as_str())
                    || card
                        .through
                        .contains(tag)
            }
            Mark::Category(category) => catalog::category(&card.block) == *category,
            Mark::Role(Role::Kept) => card
                .outputs
                .iter()
                .any(|output| output.is_kept),
            Mark::Role(Role::Stopped) => card.is_stopped,
            Mark::Role(Role::Source) => {
                let gives = !card
                    .outputs
                    .is_empty();
                // an `input` of a group reads no frame either, and is handed one by its use
                gives
                    && card.block != "input"
                    && card
                        .inputs
                        .is_empty()
            }
            Mark::Role(Role::Sink) => card.writes,
        }
    }
}

/// Returns the marks the glass lists for `document`: its tags, the categories, and the roles.
pub fn listed(document: &Document) -> Vec<Mark> {
    let tags = tags::all(document)
        .into_keys()
        .map(|tag| Mark::Tag(tag.to_owned()));
    let categories = CATEGORIES
        .iter()
        .map(|(category, _)| *category)
        .chain([OTHER])
        .map(Mark::Category);
    let roles = [
        Role::Kept,
        Role::Stopped,
        Role::Source,
        Role::Sink,
    ]
    .map(Mark::Role);
    tags.chain(categories)
        .chain(roles)
        .collect()
}
