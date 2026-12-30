//! The tags a card has that its node does not carry itself: those of the names it uses, and a
//! group card those of the nodes in it.

use polaroid_core::Document;
use polaroid_edit::{List, Root, Spot, users};

use crate::tags::{Carrier, carriers};

/// Returns for each of the `len` nodes of `list` the tags of the names it uses, and for a group
/// card those of the nodes in it, each once.
pub(super) fn through(
    document: &Document,
    list: &List,
    len: usize,
) -> Vec<Vec<String>> {
    let mut through = vec![Vec::new(); len];
    for carrier in carriers(document) {
        let tags = carrier.tags(document);
        let mut names = match &carrier {
            _ if tags.is_empty() => continue,
            Carrier::Name(name)
            | Carrier::Node(Spot {
                list: List::Group(name),
                ..
            }) => vec![name.clone()],
            Carrier::Node(_) => continue,
        };
        let mut next = 0;
        while let Some(name) = names
            .get(next)
            .cloned()
        {
            next += 1;
            for place in users(document, &name) {
                let Root::Node(Spot { list: used, at }) = place.root else {
                    continue;
                };
                if let Some(through) = through
                    .get_mut(at)
                    .filter(|_| used == *list)
                {
                    for tag in &tags {
                        if !through
                            .iter()
                            .any(|had| had == tag)
                        {
                            through.push((*tag).to_owned());
                        }
                    }
                }
                if let List::Group(group) = used
                    && !names.contains(&group)
                {
                    names.push(group);
                }
            }
        }
    }
    through
}
