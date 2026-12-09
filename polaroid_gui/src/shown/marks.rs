//! The tags a card has that its node does not carry itself: those of the names it uses.

use polaroid_core::{Document, Name};
use polaroid_edit::{List, Root, Spot, users};

use crate::tags::Carrier;

/// Returns for each of the `len` nodes of `list` the tags of the names it uses, each once.
pub(super) fn through(
    document: &Document,
    list: &List,
    len: usize,
) -> Vec<Vec<String>> {
    let mut through = vec![Vec::new(); len];
    let named = document.ui["tags"]
        .as_object()
        .into_iter()
        .flatten();
    for (name, _) in named {
        let name = Name::from(name.as_str());
        let tags = Carrier::Name(name.clone()).tags(document);
        for place in users(document, &name) {
            let Root::Node(Spot { list: used, at }) = place.root else {
                continue;
            };
            let Some(through) = through
                .get_mut(at)
                .filter(|_| used == *list)
            else {
                continue;
            };
            for tag in &tags {
                if !through
                    .iter()
                    .any(|had| had == tag)
                {
                    through.push((*tag).to_owned());
                }
            }
        }
    }
    through
}
