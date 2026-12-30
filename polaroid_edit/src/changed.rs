//! What an edit changed in a file: nothing, `ui` alone, or what the core reads.

use polaroid_core::Document;
use serde_json::Value;

/// What stands otherwise in the file after an edit than in the file before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Changed {
    /// Nothing: the two files are written alike.
    Nothing,
    /// `ui` alone, of the file or of a node, which the core carries and never reads.
    Ui,
    /// What the core reads: what was told of the file before is told of another file.
    File,
}

impl Changed {
    /// Returns what stands otherwise in `after` than in `before`.
    pub(crate) fn of(
        before: &Document,
        after: &Document,
    ) -> Changed {
        // files that differ in an order alone are equal as documents, and are written otherwise
        let is_alike = |one: &Document, other: &Document| {
            one == other && serde_json::to_string(one).ok() == serde_json::to_string(other).ok()
        };
        let bare = |document: &Document| {
            let mut bare = document.clone();
            bare.ui = Value::Null;
            let inner = bare
                .groups
                .values_mut()
                .flat_map(|group| &mut group.nodes);
            for node in bare
                .nodes
                .iter_mut()
                .chain(inner)
            {
                node.ui = Value::Null;
            }
            bare
        };
        if is_alike(before, after) {
            Changed::Nothing
        } else if is_alike(&bare(before), &bare(after)) {
            Changed::Ui
        } else {
            Changed::File
        }
    }
}
