//! The edits of tags: one carried or no longer, one named anew or taken off everything, a hue.

use std::iter;

use polaroid_core::{Document, Pointer};
use polaroid_edit::{Edit, Place, Root};
use serde_json::{Value, json};

use super::{Carrier, PALETTE, TAGS, all, carriers};

/// Writes a hue as a `ui` keeps it: `#rrggbb`.
fn hex(hue: u32) -> Value {
    json!(format!("#{hue:06x}"))
}

/// Returns the edit that puts `hue` where the `ui` of the file keeps the colour of `name` of a
/// `kind`.
fn paint(
    kind: &str,
    name: &str,
    hue: Option<Value>,
) -> Edit {
    let at = Pointer::from("/ui/colors")
        .join(kind)
        .join(name);
    Edit::Put(
        Place {
            root: Root::File,
            at,
        },
        hue,
    )
}

/// Returns the edit by which `carrier` carries `tag`, or no longer: a tag new to the file takes
/// the hue the fewest tags have, and one that nothing carries any more leaves the file.
pub fn ticked(
    document: &Document,
    carrier: &Carrier,
    tag: &str,
    is_on: bool,
) -> Edit {
    let all = all(document);
    let before = carrier.tags(document);
    let mut tags = before.clone();
    tags.retain(|carried| *carried != tag);
    if is_on {
        tags.push(tag);
    }
    let carried = (!tags.is_empty()).then(|| json!(tags));
    let having = |hue: &u32| {
        all.keys()
            .filter(|tag| document.ui["colors"]["tags"][**tag] == hex(*hue))
            .count()
    };
    let fresh = PALETTE
        .into_iter()
        .min_by_key(having)
        .map(hex);
    let colour = match (is_on, all.get(tag)) {
        (true, None) => Some(paint(TAGS, tag, fresh)),
        (false, Some(1)) if before.contains(&tag) => Some(paint(TAGS, tag, None)),
        _ => None,
    };
    Edit::All(
        iter::once(Edit::Put(carrier.place(), carried))
            .chain(colour)
            .collect(),
    )
}

/// Returns the edit that calls the tag `old` `new` wherever it is carried, or with no `new`
/// takes it off everything; none where `new` is empty or another tag.
pub fn retagged(
    document: &Document,
    old: &str,
    new: Option<&str>,
) -> Option<Edit> {
    if new.is_some_and(|new| new.is_empty() || all(document).contains_key(new)) {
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
                let tags: Vec<&str> = tags
                    .into_iter()
                    .filter_map(renamed)
                    .collect();
                Edit::Put(carrier.place(), (!tags.is_empty()).then(|| json!(tags)))
            })
    });
    let hue = &document.ui["colors"]["tags"][old];
    let moved = new
        .filter(|_| !hue.is_null())
        .map(|new| paint(TAGS, new, Some(hue.clone())));
    Some(Edit::All(
        carried
            .chain([paint(TAGS, old, None)])
            .chain(moved)
            .collect(),
    ))
}

/// Returns the edit that gives `name` of a `kind` the hue after its own in the palette.
pub fn repainted(
    document: &Document,
    kind: &str,
    name: &str,
) -> Edit {
    let held = &document.ui["colors"][kind][name];
    let next = PALETTE
        .iter()
        .position(|hue| hex(*hue) == *held)
        .map_or(0, |at| (at + 1) % PALETTE.len());
    let hue = PALETTE
        .get(next)
        .map(|hue| hex(*hue));
    paint(kind, name, hue)
}
