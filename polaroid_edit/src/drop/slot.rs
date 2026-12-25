//! A drop on a slot: what is put there, what its source is left with, and what comes out.

use polaroid_core::names::{self, Kind, holes_in};
use polaroid_core::{Document, Pointer};
use serde_json::{Value, json};

use super::entry::{held, kept_as, named, owned, part};
use super::hole::back;
use super::kept::Kept;
use super::{Carried, Slot, refer, written};
use crate::edit::{Around, Edit};
use crate::place::{List, Place, Root};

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
    let list = match &slot.place.root {
        Root::Node(spot) => spot.list.clone(),
        Root::File => List::File,
    };
    let stands = held(document, around, &slot.place).filter(|stands| !stands.is_null());
    let mut emptied = None;
    let (kind, put) = match carried {
        Carried::Name(name) => {
            let (kind, body) = named(document, name)?;
            // what no person named goes back into the slot that names it, and off its canvas
            let is_unnamed = owned(document, name).is_some();
            let is_back = is_unnamed && stands == Some(&written(&refer(kind, name), slot.takes));
            if is_back {
                kept.lay(&list, name, None);
            }
            match is_copy || is_back {
                // a copy is what the name holds, and the name stays as it was
                true => (kind, copied(kind, body, slot.takes)?),
                false => (kind, refer(kind, name)),
            }
        }
        Carried::Held(from, kind) => {
            let content = held(document, around, from)?;
            // a name is of the kind it names, whatever slot holds it
            let kind = &match names::name(content).map(|named| named.kind) {
                Some(named @ (Kind::Expression | Kind::Value)) => named,
                _ => kept_as(*kind, content),
            };
            let (one, other) = (
                from.at.as_str(),
                slot.place
                    .at
                    .as_str(),
            );
            let is_near =
                from.root == slot.place.root && (lies_in(one, other) || lies_in(other, one));
            // a hole is given by its own node alone, so it is not copied and does not leave it
            let is_hole = names::name(content)
                .is_some_and(|named| !matches!(named.kind, Kind::Expression | Kind::Value));
            let is_kept = is_hole && (is_copy || from.root != slot.place.root);
            if is_near || is_kept || content.is_null() {
                return None;
            }
            // an item let go on another of its list is put in order, and names nothing
            if !is_copy && let Some(moved) = moved(document, around, from, &slot.place) {
                return Some(moved);
            }
            let put = match (names::name(content), is_copy) {
                (Some(reference), true) => {
                    let (kind, body) = named(
                        document,
                        &reference
                            .name
                            .into(),
                    )?;
                    copied(kind, body, slot.takes)?
                }
                (Some(_), false) => {
                    emptied = Some(from);
                    content.clone()
                }
                (None, true) => copied(*kind, content, slot.takes)?,
                // what was typed becomes an entry without a name, which both slots name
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
    // a value stands under a literal where an expression is taken, and bare elsewhere
    let put = written(&put, slot.takes);
    // an entry does not name itself, and an expression is no value
    let own = slot.place.entry();
    let is_own = own.is_some() && own.as_deref() == names::name(&put).map(|named| named.name);
    if is_own || (kind == Kind::Expression && slot.takes == Kind::Value) {
        return None;
    }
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
        Some(stands) if names::name(stands).is_none() => {
            let name = kept.keep(kept_as(slot.takes, stands), stands.clone());
            kept.lay(&list, &name, Some(slot.beside?));
        }
        _ => {}
    }
    kept.put(&slot.place, Some(put));
    // a list closes up over what leaves it, so the slot is filled first
    if let Some(from) = emptied {
        kept.put(from, None);
    }
    Some(kept.whole())
}

/// Returns the edit that moves the item at `from` of a list to where its item at `to` stands,
/// those between closing up; none where the two are not items of one list.
fn moved(
    document: &Document,
    around: &Around,
    from: &Place,
    to: &Place,
) -> Option<Edit> {
    let item = |place: &Place| {
        let (list, nth) = place
            .at
            .as_str()
            .rsplit_once('/')?;
        Some((
            Pointer::from(list),
            nth.parse::<usize>()
                .ok()?,
        ))
    };
    let ((list, one), (other_list, other)) = (item(from)?, item(to)?);
    let place = Place {
        root: from.root.clone(),
        at: list,
    };
    let mut items = held(document, around, &place)?
        .as_array()?
        .clone();
    let is_one_list =
        from.root == to.root && place.at == other_list && one.max(other) < items.len();
    is_one_list.then(|| {
        let item = items.remove(one);
        items.insert(other, item);
        Edit::Put(place, Some(items.into()))
    })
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
