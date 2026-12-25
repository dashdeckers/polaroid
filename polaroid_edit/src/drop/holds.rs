//! What a slot holds, as a drop reads it.

use polaroid_core::names::{self, Kind, Reference, holes_in};
use serde_json::Value;

/// What a slot holds, as a drop reads it: asked once of what is carried, and once of what stands
/// where it is let go.
pub enum Holds<'a> {
    /// Nothing: the slot is empty.
    Nothing,
    /// The name of an expression or a value, bare or under a literal, that hands no hole on.
    Name(Reference<'a>),
    /// What holds a hole, or is one: it is moved within what has the hole, and no further.
    Hole,
    /// What was typed, a call of a kernel too, and holds no hole: a drop keeps it as an entry of
    /// its own.
    Typed,
}

impl<'a> Holds<'a> {
    /// Returns what `content` is, as `held` reads it at a place.
    pub fn of(content: &'a Value) -> Holds<'a> {
        // a call of a kernel names no entry of the file
        let named = names::name(content).filter(|named| named.kind != Kind::Kernel);
        let is_open = holes_in(content)
            .next()
            .is_some();
        match (content, named, is_open) {
            (Value::Null, ..) => Holds::Nothing,
            (.., true) => Holds::Hole,
            (_, Some(named), false) => Holds::Name(named),
            (_, None, false) => Holds::Typed,
        }
    }
}
