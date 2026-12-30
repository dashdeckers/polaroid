//! A drop: what the cursor carries, let go somewhere, as the one edit that makes.

pub(crate) mod entry;
mod holds;
mod hole;
mod kept;
mod slot;

use polaroid_core::Name;
use polaroid_core::names::{Kind, reference};
use serde_json::{Value, json};

pub use self::entry::laid;
use self::entry::{held, listed, named, owned, part};
use self::holds::Holds;
use self::hole::{banded, hollowed};
use self::kept::Kept;
use self::slot::slotted;
use crate::edit::{Around, Edit};
use crate::place::{List, Place, Spot};

/// What the cursor carries.
#[derive(Clone, Debug, PartialEq)]
pub enum Carried {
    /// An entry of the sidebar or a chip of the canvas, by its name.
    Name(Name),
    /// What a slot that takes this kind holds, lifted out of it, and what the window calls that
    /// slot: after its field, or after the argument of a call.
    Held(Place, Kind, String),
}

/// Where it is let go.
#[derive(Clone, Debug, PartialEq)]
pub enum Onto {
    /// A field, a socket or an argument of a call.
    Slot(Slot),
    /// The canvas of a list, at a point among its cards.
    Canvas(List, (i64, i64)),
    Sidebar,
    /// The rail of the card of a node, where what a field of it holds becomes a hole.
    Rail(Spot),
    /// The band of an expression that is laid open, where a piece of its body becomes a hole.
    Band(Name),
    /// The line of an entry of the sidebar, whose place in the file a name takes.
    Line(Name),
}

/// A slot: a place that takes an expression or a value.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    pub place: Place,
    pub takes: Kind,
    /// Where what it holds comes to lie as a chip when a drop pushes it out; none where there
    /// is no room for one, so nothing is dropped on what it holds.
    pub beside: Option<(i64, i64)>,
}

/// Returns the edit a drop makes, or none where the drop goes back and nothing changes.
pub fn dropped(
    document: &polaroid_core::Document,
    around: &Around,
    carried: &Carried,
    onto: &Onto,
    is_copy: bool,
) -> Option<Edit> {
    match (carried, onto) {
        (_, Onto::Slot(slot)) => slotted(document, around, carried, slot, is_copy),
        // a chip of the canvas is taken off it, and its entry stays
        (Carried::Name(name), Onto::Sidebar) => document.ui["chips"]
            .get(name.as_str())
            .and_then(|_| listed(document, name)),
        (Carried::Held(from, _, called), Onto::Rail(spot)) => {
            hollowed(document, around, from, called, spot)
        }
        (Carried::Held(from, _, called), Onto::Band(name)) => {
            banded(document, around, from, called, name)
        }
        (Carried::Held(from, kind, _), Onto::Sidebar) => {
            lifted(document, around, (from, *kind), None, is_copy)
        }
        (Carried::Name(_), Onto::Rail(_) | Onto::Band(_)) => None,
        (Carried::Name(name), Onto::Canvas(list, at)) => {
            let (kind, body) = named(document, name)?;
            match is_copy {
                false => laid(list, name, Some(*at)),
                // a copy is a new chip, which no person named
                true => {
                    let mut kept = Kept::new(document, around);
                    let copy = kept.keep(kind, body.clone());
                    kept.lay(list, &copy, Some(*at));
                    Some(kept.whole())
                }
            }
        }
        (Carried::Held(from, kind, _), Onto::Canvas(list, at)) => {
            lifted(document, around, (from, *kind), Some((list, *at)), is_copy)
        }
        (Carried::Name(name), Onto::Line(over)) => {
            let places = |name: &Name| {
                [
                    document
                        .expressions
                        .get_index_of(name),
                    document
                        .values
                        .get_index_of(name),
                    document
                        .groups
                        .get_index_of(name),
                ]
            };
            // an entry takes the place of one that the same field of the file holds
            let to = places(name)
                .into_iter()
                .zip(places(over))
                .find_map(|(from, to)| from.and(to))
                .filter(|_| name != over)?;
            Some(Edit::Order(name.clone(), to))
        }
        (Carried::Held(..), Onto::Line(_)) => None,
    }
}

/// Returns the edit that lifts what the slot `from` holds out of it: onto the canvas at `at`
/// as a chip, or with no place there into the sidebar, as an entry of a person's own.
fn lifted(
    document: &polaroid_core::Document,
    around: &Around,
    (from, kind): (&Place, Kind),
    at: Option<(&List, (i64, i64))>,
    is_copy: bool,
) -> Option<Edit> {
    let content = held(document, around, from)?;
    match Holds::of(content) {
        // a name lifted out of a slot is laid as a chip or listed, and the slot keeps it
        Holds::Name(named) => {
            let name = named.name.into();
            return match at {
                Some((list, at)) => laid(list, &name, Some(at)),
                None => owned(document, &name),
            };
        }
        // a part of a value is named where it lies, so only what else was typed is kept
        Holds::Typed if part(from).is_none() => {}
        // an entry made of what holds a hole would take the hole from what has it
        Holds::Nothing | Holds::Hole | Holds::Typed => return None,
    }
    let mut kept = Kept::new(document, around);
    let name = kept.keep(kind, content.clone());
    if !is_copy {
        kept.put(from, Some(refer(kind, &name)));
    }
    Some(match at {
        Some((list, at)) => {
            kept.lay(list, &name, Some(at));
            kept.whole()
        }
        None => kept.own(),
    })
}

/// Returns the reference to the entry `name` of `kind`, as the file writes it.
fn refer(
    kind: Kind,
    name: &Name,
) -> Value {
    json!({ kind.key(): name.as_str() })
}

/// Returns the name `named` as the file writes it in a slot that takes `takes`: a value under
/// a literal where an expression is taken, and bare elsewhere. Anything else is as it was.
pub fn written(
    named: &Value,
    takes: Kind,
) -> Value {
    let bare = named
        .get("Literal")
        .unwrap_or(named);
    match (reference(bare).map(|named| named.kind), takes) {
        (Some(Kind::Value), Kind::Expression) => json!({ "Literal": bare }),
        (Some(Kind::Value), _) => bare.clone(),
        _ => named.clone(),
    }
}
