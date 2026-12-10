//! What a drop reads of the file: what stands at a place, an entry by its name, a part of a
//! value, and where a chip lies.

use polaroid_core::names::Kind;
use polaroid_core::{Document, Name, Pointer};
use serde_json::{Value, json};

use crate::edit::{Around, Edit};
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

/// Returns the name that reads the part of a value that lies at `place`, where it is one.
pub fn part(place: &Place) -> Option<Value> {
    let keys: Vec<String> = place
        .at
        .keys()
        .collect();
    let [list, name, rest @ ..] = keys.as_slice() else {
        return None;
    };
    let at = rest
        .iter()
        .fold(Pointer::from(""), |at, key| at.join(key));
    let is_part = place.root == Root::File && list == "values" && !rest.is_empty();
    is_part.then(|| json!({ Kind::Value.key(): name, "at": at.as_str() }))
}

/// Returns what `content` out of a slot that takes `kind` is kept as. A socket takes whatever
/// its hole is given, so what it holds is an expression where it is an object, else a value.
pub fn kept_as(
    kind: Kind,
    content: &Value,
) -> Kind {
    match (kind, content) {
        (Kind::Hole, Value::Object(_)) => Kind::Expression,
        (Kind::Hole, _) => Kind::Value,
        (kind, _) => kind,
    }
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

/// Returns the edit that takes the chip of `name` off the file's canvas. An entry without a
/// name is a person's own from then on, under the name it was kept by, so the sidebar lists it.
pub fn listed(
    document: &Document,
    name: &Name,
) -> Option<Edit> {
    let off = laid(&List::File, name, None)?;
    Some(match owned(document, name) {
        Some(own) => Edit::All(vec![own, off]),
        None => off,
    })
}

/// Returns the edit that has the entry `name` be a person's own, so the sidebar lists it; none
/// where it is that already.
pub fn owned(
    document: &Document,
    name: &Name,
) -> Option<Edit> {
    let unnamed = document.ui["unnamed"].as_array()?;
    let others: Vec<Value> = unnamed
        .iter()
        .filter(|kept| kept.as_str() != Some(name.as_str()))
        .cloned()
        .collect();
    let place = Place {
        root: Root::File,
        at: "/ui/unnamed".into(),
    };
    (others.len() < unnamed.len()).then(|| Edit::Put(place, Some(Value::Array(others))))
}
