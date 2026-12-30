//! The entries without a name that a drop makes, and the one edit they are made in.

use polaroid_core::names::Kind;
use polaroid_core::{Document, Name, Pointer};
use serde_json::{Value, json};

use super::entry::laid;
use crate::edit::{Around, Edit};
use crate::free::free_but;
use crate::place::{List, Place, Root};

/// The entries without a name that a drop makes, and where their chips lie.
pub struct Kept<'a> {
    document: &'a Document,
    around: &'a Around,
    names: Vec<Name>,
    edits: Vec<Edit>,
}

impl<'a> Kept<'a> {
    /// Returns a drop into `document` that has kept nothing yet.
    pub fn new(
        document: &'a Document,
        around: &'a Around,
    ) -> Kept<'a> {
        Kept {
            document,
            around,
            names: Vec::new(),
            edits: Vec::new(),
        }
    }

    /// Keeps `content` as an entry of `kind` that no person named, and returns its name.
    pub fn keep(
        &mut self,
        kind: Kind,
        content: Value,
    ) -> Name {
        let (field, stem) = match kind {
            Kind::Value => ("values", "value"),
            _ => ("expressions", "expression"),
        };
        // a second one of the same drop takes no name the first has
        let name = free_but(self.document, self.around, stem, |name| {
            self.names
                .contains(&name.into())
        });
        let place = Place {
            root: Root::File,
            at: Pointer::from("")
                .join(field)
                .join(name.as_str()),
        };
        self.edits
            .push(Edit::Put(place, Some(content)));
        self.names
            .push(name.clone());
        name
    }

    /// Lays the chip of `name` at `at` on the canvas of `list`, or takes it off, where the file
    /// keeps such a place.
    pub fn lay(
        &mut self,
        list: &List,
        name: &Name,
        at: Option<(i64, i64)>,
    ) {
        self.edits
            .extend(laid(list, name, at));
    }

    /// Puts `value` at `place` as a part of the drop, or takes out what is there.
    pub fn put(
        &mut self,
        place: &Place,
        value: Option<Value>,
    ) {
        self.edits
            .push(Edit::Put(place.clone(), value));
    }

    /// Returns the one edit of the drop, the entries it kept a person's own under their names.
    pub fn own(self) -> Edit {
        Edit::All(self.edits)
    }

    /// Returns the one edit of the drop, the entries it kept listed as those without a name.
    pub fn whole(mut self) -> Edit {
        if !self
            .names
            .is_empty()
        {
            let mut unnamed = self.document.ui["unnamed"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            unnamed.extend(
                self.names
                    .iter()
                    .map(|name| json!(name.as_str())),
            );
            let place = Place {
                root: Root::File,
                at: "/ui/unnamed".into(),
            };
            self.edits
                .push(Edit::Put(place, Some(Value::Array(unnamed))));
        }
        self.own()
    }
}
