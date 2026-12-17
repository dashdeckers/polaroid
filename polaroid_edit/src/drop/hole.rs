//! Holes that a drop makes and puts back: on the rail of a card, on the band of an
//! expression, and where a hole stands.

use std::iter;

use polaroid_core::names::{self, Kind, holes_in, reference};
use polaroid_core::{Document, Name, Pointer};
use serde_json::{Value, json};

use super::Slot;
use super::entry::held;
use crate::edit::{Around, Edit};
use crate::free::numbered;
use crate::place::{Place, Root, Spot};
use crate::questions::{holes, users};

/// Returns the name of the hole that `content`, which lies at the keys `under` what has the
/// hole, becomes there: after what it named or after its field, with a number where that
/// `is_taken`. Nothing becomes no hole, and neither does what holds one.
fn hole(
    content: &Value,
    under: &[String],
    is_taken: impl Fn(&str) -> bool,
) -> Option<String> {
    let is_whole = !content.is_null()
        && holes_in(content)
            .next()
            .is_none();
    let field = under
        .iter()
        .rfind(|key| {
            key.parse::<usize>()
                .is_err()
        })
        .filter(|_| is_whole)?;
    let stem = names::name(content).map_or(field.as_str(), |named| named.name);
    Some(match is_taken(stem) {
        true => numbered(stem, 2, is_taken),
        false => stem.to_owned(),
    })
}

/// Returns the edit that makes a hole of what the field at `from` of the node at `spot` holds:
/// the hole stands there, and the node gives it what stood there.
pub fn hollowed(
    document: &Document,
    around: &Around,
    from: &Place,
    spot: &Spot,
) -> Option<Edit> {
    let content = held(document, around, from)?;
    let node = spot.node(document, around)?;
    let keys: Vec<String> = from
        .at
        .keys()
        .collect();
    let [field, under @ ..] = keys.as_slice() else {
        return None;
    };
    let holes = holes(document, around, spot);
    let is_taken = |name: &str| {
        node.with
            .contains_key(name)
            || holes
                .iter()
                .any(|hole| hole == name)
    };
    let is_field = from.root == Root::Node(spot.clone()) && field == "args";
    let name = hole(content, under, is_taken).filter(|_| is_field)?;
    let socket = Place {
        root: from.root.clone(),
        at: Pointer::from("/with").join(&name),
    };
    Some(Edit::All(vec![
        Edit::Put(from.clone(), Some(json!({ Kind::Hole.key(): name }))),
        Edit::Put(socket, Some(content.clone())),
    ]))
}

/// Returns the edit that makes a hole of the piece at `from` of the body of the expression
/// `name`: the hole stands there, and every place that names the expression gives it the piece.
pub fn banded(
    document: &Document,
    around: &Around,
    from: &Place,
    name: &Name,
) -> Option<Edit> {
    let content = held(document, around, from)?;
    let body = document
        .expressions
        .get(name)?;
    let keys: Vec<String> = from
        .at
        .keys()
        .collect();
    let [list, entry, under @ ..] = keys.as_slice() else {
        return None;
    };
    let is_piece = from.root == Root::File && list == "expressions" && entry == name.as_str();
    let is_taken = |hole: &str| holes_in(body).any(|taken| taken == hole);
    let hole = hole(content, under, is_taken).filter(|_| is_piece)?;
    let given = users(document, name)
        .into_iter()
        .map(|user| {
            let socket = Place {
                root: user.root,
                at: user
                    .at
                    .join("with")
                    .join(&hole),
            };
            Edit::Put(socket, Some(content.clone()))
        });
    let stands = Edit::Put(from.clone(), Some(json!({ Kind::Hole.key(): hole })));
    Some(Edit::All(
        iter::once(stands)
            .chain(given)
            .collect(),
    ))
}

/// Returns the edit that puts what the socket at `from` holds back where its hole stands, at
/// `slot`; none where `slot` does not hold the hole of that socket.
pub fn back(
    document: &Document,
    around: &Around,
    from: &Place,
    slot: &Slot,
) -> Option<Edit> {
    let content = held(document, around, from)?;
    let stands = held(document, around, &slot.place).and_then(reference)?;
    let keys: Vec<String> = from
        .at
        .keys()
        .collect();
    let is_socket =
        from.root == slot.place.root && stands.kind == Kind::Hole && keys == ["with", stands.name];
    is_socket.then(|| Edit::Put(slot.place.clone(), Some(content.clone())))
}
