//! What a drop reads of the file and keeps in it: what stands at a place, an entry by its name,
//! and the entries without a name that it makes.

use polaroid_core::names::Kind;
use polaroid_core::{Document, Name, Pointer};
use serde_json::{Value, json};

use crate::edit::{Around, Edit};
use crate::free::free_but;
use crate::place::{List, Place, Root};

/// Returns what stands at `place`: in the args or the `with` of a node, or in an expression or
/// a value of the file.
pub fn held<'a>(
    document: &'a Document,
    around: &'a Around,
    place: &Place,
) -> Option<&'a Value> {
    let mut keys = place.at.keys();
    let field = keys.next()?;
    let whole = match &place.root {
        Root::Node(spot) => {
            let node = spot.node(document, around)?;
            match field.as_str() {
                "args" => &node.args,
                "with" => node
                    .with
                    .get(&keys.next()?)?,
                _ => return None,
            }
        }
        Root::File => {
            let name = Name::from(
                keys.next()?
                    .as_str(),
            );
            match field.as_str() {
                "expressions" => document
                    .expressions
                    .get(&name)?,
                "values" => document
                    .values
                    .get(&name)?,
                _ => return None,
            }
        }
    };
    let rest = keys.fold(Pointer::from(""), |at, key| at.join(&key));
    whole.pointer(rest.as_str())
}

/// Returns what the entry `name` is and holds: an expression, or a value.
pub fn named<'a>(
    document: &'a Document,
    name: &Name,
) -> Option<(Kind, &'a Value)> {
    let expression = document
        .expressions
        .get(name)
        .map(|body| (Kind::Expression, body));
    let value = document
        .values
        .get(name)
        .map(|value| (Kind::Value, value));
    expression.or(value)
}

/// Returns where the file keeps the place of the chip `name` on the canvas of `list`.
fn chip(
    list: &List,
    name: &Name,
) -> Option<Place> {
    let chips = match list {
        List::File => Pointer::from("/ui/chips"),
        List::Group(group) => Pointer::from("/ui/groups")
            .join(group.as_str())
            .join("chips"),
        List::Library(_) => return None,
    };
    Some(Place {
        root: Root::File,
        at: chips.join(name.as_str()),
    })
}

/// Returns the edit that lays the chip `name` at `at` on the canvas of `list`, or takes it off.
pub fn laid(
    list: &List,
    name: &Name,
    at: Option<(i64, i64)>,
) -> Option<Edit> {
    let at = at.map(|(x, y)| json!({ "x": x, "y": y }));
    Some(Edit::Put(chip(list, name)?, at))
}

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
        let name = free_but(self.document, self.around, stem, &self.names);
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

    /// Lays the chip of `name` at `at` on the canvas of `list`, where the file keeps such a place.
    pub fn lay(
        &mut self,
        list: &List,
        name: &Name,
        at: (i64, i64),
    ) {
        self.edits
            .extend(laid(list, name, Some(at)));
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
        Edit::All(self.edits)
    }
}
