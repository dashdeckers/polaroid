//! `apply`: an edit made on a copy of the document, whole or not at all.

pub(crate) mod group;
pub(crate) mod names;
mod nodes;
mod pointer;
mod put;
mod tidy;
mod ungroup;
pub(crate) mod walk;
pub(crate) mod wires;

use polaroid_core::Document;

use self::group::group;
use self::nodes::{add, keep, remove, rename};
use self::put::put;
use self::tidy::tidy;
use self::ungroup::ungroup;
use crate::changed::Changed;
use crate::edit::{Applied, Around, Came, Edit};

/// Applies `edit` to a copy of `document`: the file after it, or why it cannot be made.
pub fn apply(
    document: &Document,
    around: &Around,
    edit: &Edit,
) -> Result<Applied, String> {
    let mut after = document.clone();
    let came = made(&mut after, around, edit)?;
    tidy(document, &mut after, &came);
    let is_block = |name: &str| {
        around
            .blocks
            .contains_key(name)
    };
    match (document.refused(is_block), after.refused(is_block)) {
        (None, Some(fault)) => Err(fault.why),
        _ => Ok(Applied {
            changed: Changed::of(document, &after),
            document: after,
            came,
        }),
    }
}

/// Makes `edit` in `document`, which the caller drops if it fails halfway.
fn made(
    document: &mut Document,
    around: &Around,
    edit: &Edit,
) -> Result<Came, String> {
    match edit {
        Edit::Put(place, value) => put(document, place, value.clone()),
        Edit::Add(list, nodes) => add(document, list, nodes),
        Edit::Remove(list, places) => remove(document, list, places),
        Edit::Keep(frame, is_kept) => {
            keep(document, frame, *is_kept);
            Ok(Came::default())
        }
        Edit::RenameNode(spot, id) => rename(document, spot, id),
        Edit::RenameName(from, to) => names::rename(document, from, to),
        Edit::Order(name, to) => names::order(document, name, *to),
        Edit::Group(list, places, name) => group(document, around, list, places, name),
        Edit::Ungroup(spot) => ungroup(document, around, spot),
        Edit::All(edits) => edits
            .iter()
            .try_fold(Came::default(), |came, edit| {
                Ok(came.then(made(document, around, edit)?))
            }),
    }
}
