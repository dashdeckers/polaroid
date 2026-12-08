//! The ring around each card that uses the chip the cursor is on.

use iced::Color;
use polaroid_core::{Document, Name};
use polaroid_edit::{List, Root, Spot, users};
use polaroid_iced::theme::Scheme;

use crate::tags::{self, Carrier};

/// Returns where each node of the file stands that uses `name`: itself, or an entry that
/// names it, however far.
pub fn using(
    document: &Document,
    name: &Name,
) -> Vec<usize> {
    let (mut names, mut nodes) = (vec![name.clone()], Vec::new());
    let mut next = 0;
    while let Some(name) = names
        .get(next)
        .cloned()
    {
        next += 1;
        for place in users(document, &name) {
            let entry = place
                .at
                .keys()
                .nth(1)
                .map(|entry| Name::from(entry.as_str()));
            match (place.root, entry) {
                (Root::Node(spot), _) if spot.list == List::File => nodes.push(spot.at),
                (Root::File, Some(entry)) if !names.contains(&entry) => names.push(entry),
                _ => {}
            }
        }
    }
    nodes
}

/// Returns the colour the users of the chip of `name` are ringed in: that of its first tag,
/// or the primary one of `scheme`.
pub fn hue(
    document: &Document,
    name: &Name,
    scheme: &Scheme,
) -> Color {
    Carrier::Name(name.clone())
        .tags(document)
        .first()
        .map_or(scheme.primary.color, |tag| tags::color(&document.ui, tag))
}

/// Checks whether the node at `spot` is among `nodes` of the file's own.
pub fn is_among(
    spot: &Spot,
    nodes: &[usize],
) -> bool {
    spot.list == List::File && nodes.contains(&spot.at)
}
