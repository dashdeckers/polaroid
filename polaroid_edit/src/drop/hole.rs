//! Holes that a drop makes and puts back: on the rail of a card, on the band of an
//! expression, and where a hole stands.

use std::iter;

use polaroid_core::names::{Kind, holes_in, reference};
use polaroid_core::{Document, Name, Pointer};
use serde_json::{Value, json};

use super::Slot;
use super::entry::held;
use super::holds::Holds;
use crate::edit::{Around, Edit};
use crate::free::numbered;
use crate::place::{Place, Root, Spot};
use crate::questions::{holes, users};

/// Returns the name of the hole that `content` becomes: after what it named or after what its
/// slot is `called`, with a number where that `is_taken`. Nothing becomes no hole, and neither
/// does what holds one.
fn hole(
    content: &Value,
    called: &str,
    is_taken: impl Fn(&str) -> bool,
) -> Option<String> {
    let stem = match Holds::of(content) {
        Holds::Name(named) => named.name,
        Holds::Typed => called,
        Holds::Nothing | Holds::Hole => return None,
    };
    (!called.is_empty()).then(|| match is_taken(stem) {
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
    called: &str,
    spot: &Spot,
) -> Option<Edit> {
    let content = held(document, around, from)?;
    let node = spot.node(document, around)?;
    let holes = holes(document, around, spot);
    let is_taken = |name: &str| {
        node.with
            .contains_key(name)
            || holes
                .iter()
                .any(|hole| hole == name)
    };
    let is_field = from.root == Root::Node(spot.clone())
        && from
            .at
            .as_str()
            .starts_with("/args/");
    let name = hole(content, called, is_taken).filter(|_| is_field)?;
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
    called: &str,
    name: &Name,
) -> Option<Edit> {
    let content = held(document, around, from)?;
    let body = document
        .expressions
        .get(name)?;
    // the pointer to what lies in the body ends in a stroke, so that it leads no other name
    let inside = Pointer::from("/expressions")
        .join(name.as_str())
        .join("");
    let is_piece = from.root == Root::File
        && from
            .at
            .as_str()
            .starts_with(inside.as_str());
    let is_taken = |hole: &str| holes_in(body).any(|taken| taken == hole);
    let hole = hole(content, called, is_taken).filter(|_| is_piece)?;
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
/// `slot`; none where `slot` does not hold the hole of that socket, or where another call gives
/// that hole something else.
pub fn back(
    document: &Document,
    around: &Around,
    from: &Place,
    slot: &Slot,
) -> Option<Edit> {
    let content = held(document, around, from)?;
    let hole = held(document, around, &slot.place)
        .and_then(reference)
        .filter(|stands| stands.kind == Kind::Hole)?;
    let is_open = holes_in(content)
        .next()
        .is_some();
    // a hole on a card is given by its node alone, though the node stands in a group
    let function = slot
        .place
        .entry()
        .filter(|_| slot.place.root == Root::File);
    let mut sockets = match function {
        // a hole in what a call gives is of what the call stands in, and not of the function
        Some(_) if is_open => return None,
        // a hole of a function is given by each of its calls
        Some(function) => users(document, &Name::from(function.as_str())),
        None => vec![Place {
            at: "".into(),
            ..slot.place.clone()
        }],
    };
    for socket in &mut sockets {
        socket.at = socket
            .at
            .join("with")
            .join(hole.name);
    }
    // where the calls give it different things, one of them alone does not go back
    let is_back = sockets.contains(from)
        && sockets
            .iter()
            .all(|socket| held(document, around, socket) == Some(content));
    is_back.then(|| Edit::Put(slot.place.clone(), Some(content.clone())))
}
