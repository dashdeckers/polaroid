//! A drop on a slot: what is put there, what its source is left with, and what comes out.

use polaroid_core::Document;
use polaroid_core::names::{Kind, holes_in, reference};
use serde_json::{Value, json};

use super::entry::{held, kept_as, named, part};
use super::hole::back;
use super::kept::Kept;
use super::{Carried, Slot, refer};
use crate::edit::{Around, Edit};
use crate::place::{List, Root};

/// Returns the edit of what is `carried` let go on `slot`, or none where the drop goes back.
pub fn slotted(
    document: &Document,
    around: &Around,
    carried: &Carried,
    slot: &Slot,
    is_copy: bool,
) -> Option<Edit> {
    // what a socket holds goes back where its hole stands, and the hole is gone with it
    if let Carried::Held(from, _) = carried
        && let Some(back) = back(document, around, from, slot)
    {
        return Some(back);
    }
    let mut kept = Kept::new(document, around);
    let (kind, put) = match carried {
        Carried::Name(name) => {
            let (kind, body) = named(document, name)?;
            match is_copy {
                // a copy is what the name holds, and the name stays as it was
                true => (kind, copied(kind, body, slot.takes)?),
                false => (kind, refer(kind, name)),
            }
        }
        Carried::Held(from, kind) => {
            let content = held(document, around, from)?;
            let kind = &kept_as(*kind, content);
            // nothing is let go where it came from, nor inside or around that
            let (one, other) = (
                from.at.as_str(),
                slot.place
                    .at
                    .as_str(),
            );
            let is_near =
                from.root == slot.place.root && (lies_in(one, other) || lies_in(other, one));
            // a hole is given by its own node alone, so it is not copied and does not leave it
            let is_hole = reference(content)
                .is_some_and(|named| !matches!(named.kind, Kind::Expression | Kind::Value));
            let is_kept = is_hole && (is_copy || from.root != slot.place.root);
            if is_near || is_kept || content.is_null() {
                return None;
            }
            let put = match (reference(content), is_copy) {
                // a copy of a name is what the name holds
                (Some(reference), true) => {
                    let (kind, body) = named(
                        document,
                        &reference
                            .name
                            .into(),
                    )?;
                    copied(kind, body, slot.takes)?
                }
                // a name leaves the slot it came from
                (Some(_), false) => {
                    kept.put(from, None);
                    content.clone()
                }
                (None, true) => copied(*kind, content, slot.takes)?,
                // a part of a value is named where it lies, and what else was typed becomes an
                // entry without a name, which both slots name
                (None, false) => part(from).unwrap_or_else(|| {
                    let name = kept.keep(*kind, content.clone());
                    let named = refer(*kind, &name);
                    kept.put(from, Some(named.clone()));
                    named
                }),
            };
            (*kind, put)
        }
    };
    // an expression is no value, a value stands where an expression is taken, and an entry
    // does not name itself
    let own = match &slot.place.root {
        Root::File => slot
            .place
            .at
            .keys()
            .nth(1),
        Root::Node(_) => None,
    };
    let is_own = own.is_some() && own.as_deref() == reference(&put).map(|named| named.name);
    if is_own || (kind == Kind::Expression && slot.takes == Kind::Value) {
        return None;
    }
    let stands = held(document, around, &slot.place).filter(|stands| !stands.is_null());
    match stands {
        // a hole is not pushed out, so what holds one takes nothing
        Some(stands)
            if holes_in(stands)
                .next()
                .is_some() =>
        {
            return None;
        }
        // a name is replaced, and what was typed comes out beside its card as a chip
        Some(stands) if reference(stands).is_none() => {
            let list = match &slot.place.root {
                Root::Node(spot) => spot.list.clone(),
                Root::File => List::File,
            };
            let name = kept.keep(kept_as(slot.takes, stands), stands.clone());
            kept.lay(&list, &name, slot.beside?);
        }
        _ => {}
    }
    kept.put(&slot.place, Some(put));
    Some(kept.whole())
}

/// Checks whether the pointer `inner` is `outer` or lies under it.
fn lies_in(
    inner: &str,
    outer: &str,
) -> bool {
    inner
        .strip_prefix(outer)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Returns a copy of `content` of `kind` for a slot that takes `takes`: itself, or the literal
/// of a plain value where an expression is taken; none for what holds a hole.
fn copied(
    kind: Kind,
    content: &Value,
    takes: Kind,
) -> Option<Value> {
    if holes_in(content)
        .next()
        .is_some()
    {
        return None;
    }
    let literal = match content {
        Value::Number(number) if number.is_f64() => json!({ "Dyn": { "Float": number } }),
        Value::Number(number) => json!({ "Dyn": { "Int": number } }),
        Value::String(text) => json!({ "Scalar": { "String": text } }),
        Value::Bool(flag) => json!({ "Scalar": { "Boolean": flag } }),
        _ => Value::Null,
    };
    match (kind, takes) {
        (Kind::Value, Kind::Expression) => {
            (!literal.is_null()).then(|| json!({ "Literal": literal }))
        }
        _ => Some(content.clone()),
    }
}
