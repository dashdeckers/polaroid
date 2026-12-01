//! `apply`: an edit made on a copy of the document, whole or not at all.

mod pointer;
mod put;

use polaroid_core::Document;

use self::put::put;
use crate::edit::{Applied, Around, Came, Edit};

/// Applies `edit` to a copy of `document`: the file after it, or why it cannot be made.
pub fn apply(
    document: &Document,
    around: &Around,
    edit: &Edit,
) -> Result<Applied, String> {
    let mut after = document.clone();
    let came = made(&mut after, edit)?;
    let is_block = |name: &str| {
        around
            .blocks
            .contains(name)
    };
    match (document.refused(is_block), after.refused(is_block)) {
        (None, Some(fault)) => Err(fault.why),
        _ => Ok(Applied {
            document: after,
            came,
        }),
    }
}

/// Makes `edit` in `document`, which the caller drops if it fails halfway.
fn made(
    document: &mut Document,
    edit: &Edit,
) -> Result<Came, String> {
    match edit {
        Edit::Put(place, value) => put(document, place, value.clone()),
        Edit::All(edits) => edits
            .iter()
            .try_fold(Came::default(), |came, edit| {
                Ok(came.then(made(document, edit)?))
            }),
    }
}
