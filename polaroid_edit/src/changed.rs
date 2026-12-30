//! What an edit changed in a file: nothing, a look, `ui` alone, or what the core reads.

use polaroid_core::Document;
use serde_json::Value;

/// What stands otherwise in the file after an edit than in the file before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Changed {
    /// Nothing: the two files are written alike.
    Nothing,
    /// How cards and entries lie open, in `ui` alone, which is how the file is looked at.
    Look,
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
        let bare = |document: &Document, clear: fn(&mut Value)| {
            let mut bare = document.clone();
            clear(&mut bare.ui);
            let inner = bare
                .groups
                .values_mut()
                .flat_map(|group| &mut group.nodes);
            for node in bare
                .nodes
                .iter_mut()
                .chain(inner)
            {
                clear(&mut node.ui);
            }
            bare
        };
        // a `ui` that says nothing but what lies open is as none
        let close = |ui: &mut Value| {
            if let Value::Object(fields) = ui {
                fields.shift_remove("open");
                if fields.is_empty() {
                    *ui = Value::Null;
                }
            }
        };
        let empty = |ui: &mut Value| *ui = Value::Null;
        if is_alike(before, after) {
            Changed::Nothing
        } else if is_alike(&bare(before, close), &bare(after, close)) {
            Changed::Look
        } else if is_alike(&bare(before, empty), &bare(after, empty)) {
            Changed::Ui
        } else {
            Changed::File
        }
    }
}
