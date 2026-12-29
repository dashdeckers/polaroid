//! The edits of tags: one carried or no longer, one named anew or taken off everything, a hue,
//! and the colours that fit the tags in use.

use indexmap::IndexSet;
use polaroid_core::{Document, Pointer};
use polaroid_edit::{Edit, Place, Root};
use serde_json::{Map, Value, json};

use super::{Carrier, PALETTE, TAGS, all, carriers};

/// Writes a hue as a `ui` keeps it: `#rrggbb`.
fn hex(hue: u32) -> Value {
    json!(format!("#{hue:06x}"))
}

/// Returns the edit that puts `hue` where the `ui` of the file keeps the colour of `tag`.
fn paint(
    tag: &str,
    hue: Option<Value>,
) -> Edit {
    let at = Pointer::from("/ui/colors")
        .join(TAGS)
        .join(tag);
    Edit::Put(
        Place {
            root: Root::File,
            at,
        },
        hue,
    )
}

/// Returns the edit by which `carrier` carries `tag`, or no longer.
pub fn ticked(
    document: &Document,
    carrier: &Carrier,
    tag: &str,
    is_on: bool,
) -> Edit {
    let mut tags = carrier.tags(document);
    tags.retain(|carried| *carried != tag);
    if is_on {
        tags.push(tag);
    }
    Edit::Put(carrier.place(), (!tags.is_empty()).then(|| json!(tags)))
}

/// Returns the edits that make the colours the `ui` of `document` keeps those of its tags in
/// use: a tag without one takes the hue the fewest have, and one that nothing carries has none.
/// There are none where a person wrote something else than an object for the colours.
pub(crate) fn fitted(document: &Document) -> Vec<Edit> {
    let all = all(document);
    let colors = &document.ui["colors"];
    let kept = &colors[TAGS];
    if [&document.ui, colors, kept]
        .iter()
        .any(|at| !at.is_null() && !at.is_object())
    {
        return Vec::new();
    }
    let mut held: Vec<Value> = all
        .keys()
        .map(|tag| kept[*tag].clone())
        .collect();
    let fresh: Vec<Edit> = all
        .keys()
        .filter(|tag| kept[**tag].is_null())
        .map(|tag| {
            let having = |hue: &u32| {
                held.iter()
                    .filter(|held| **held == hex(*hue))
                    .count()
            };
            let hue = PALETTE
                .into_iter()
                .min_by_key(having)
                .map(hex);
            held.extend(hue.clone());
            paint(tag, hue)
        })
        .collect();
    kept.as_object()
        .into_iter()
        .flat_map(Map::keys)
        .filter(|tag| !all.contains_key(tag.as_str()))
        .map(|tag| paint(tag, None))
        .chain(fresh)
        .collect()
}

/// Returns the edit that calls the tag `old` `new` wherever it is carried, or with no `new`
/// takes it off everything, and is one with `new` where that is a tag too; none where `new` is
/// empty or `old` itself.
pub fn retagged(
    document: &Document,
    old: &str,
    new: Option<&str>,
) -> Option<Edit> {
    if new.is_some_and(|new| new.is_empty() || new == old) {
        return None;
    }
    let carried = carriers(document).filter_map(|carrier| {
        let tags = carrier.tags(document);
        let renamed = |tag| match tag == old {
            true => new,
            false => Some(tag),
        };
        tags.contains(&old)
            .then(|| {
                let tags: IndexSet<&str> = tags
                    .into_iter()
                    .filter_map(renamed)
                    .collect();
                let tags = (!tags.is_empty()).then(|| Value::from_iter(tags));
                Edit::Put(carrier.place(), tags)
            })
    });
    let hue = &document.ui["colors"]["tags"][old];
    let moved = new
        .filter(|new| !hue.is_null() && !all(document).contains_key(*new))
        .map(|new| paint(new, Some(hue.clone())));
    Some(Edit::All(
        carried
            .chain(moved)
            .collect(),
    ))
}

/// Returns the edit that gives `tag` the hue after its own in the palette.
pub fn repainted(
    document: &Document,
    tag: &str,
) -> Edit {
    let held = &document.ui["colors"][TAGS][tag];
    let next = PALETTE
        .iter()
        .position(|hue| hex(*hue) == *held)
        .map_or(0, |at| (at + 1) % PALETTE.len());
    let hue = PALETTE
        .get(next)
        .map(|hue| hex(*hue));
    paint(tag, hue)
}
