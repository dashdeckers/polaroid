//! A drop on a slot: what is put there, what its source is left with, and what comes out.

use polaroid_core::names::{self, Kind, holes_in};
use polaroid_core::{Document, Pointer};
use serde_json::{Value, json};

use super::entry::{held, named, owned, part};
use super::holds::Holds;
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
    let to = slot
        .place
        .at
        .as_str();
    // the default of a group is plain JSON, which names nothing
    if to.starts_with("/groups/") {
        return None;
    }
    // what a socket holds goes back where its hole stands, and the hole is gone with it
    if let Carried::Held(from, ..) = carried
        && let Some(back) = back(document, around, from, slot)
    {
        return Some(back);
    }
    let mut kept = Kept::new(document, around);
    let list = match &slot.place.root {
        Root::Node(spot) => spot.list.clone(),
        Root::File => List::File,
    };
    let stands = held(document, around, &slot.place);
    // the whole of an entry is taken by nothing but its first content
    let is_entry = slot.place.root == Root::File
        && slot
            .place
            .at
            .keys()
            .count()
            == 2;
    if is_entry && stands.is_some_and(|stands| !stands.is_null()) {
        return None;
    }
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
        Carried::Held(from, kind, _) => {
            let content = held(document, around, from)?;
            let holds = Holds::of(content);
            // what a method takes lies four keys deep at least, and is read by its place: that
            // stays, and what a function is given is read by its name
            let keys: Vec<String> = from
                .at
                .keys()
                .collect();
            let is_taken = *kind == Kind::Expression
                && matches!(&keys[..], [_, _, .., above, _] if above != "with");
            let left = is_taken.then_some(Value::Null);
            // a name is of the kind it names, whatever slot holds it
            let kind = &match &holds {
                Holds::Name(named) => named.kind,
                _ => *kind,
            };
            let one = from.at.as_str();
            let is_near = from.root == slot.place.root && (lies_in(one, to) || lies_in(to, one));
            if is_near || matches!(holds, Holds::Nothing) {
                return None;
            }
            // an item let go on another of its list is put in order, and names nothing
            if !is_copy && let Some(moved) = moved(document, around, from, &slot.place) {
                return Some(moved);
            }
            // a hole keeps to the args of its card, to what the card gives, or to its entry
            let is_home = from.root == slot.place.root
                && from.entry() == slot.place.entry()
                && lies_in(one, "/with") == lies_in(to, "/with");
            // a name stands in any slot, and a value typed around a hole is no expression
            let is_raw = (*kind, slot.takes) == (Kind::Value, Kind::Expression)
                && names::name(content).is_none();
            let put = match (holds, is_copy, is_home && !is_raw) {
                (Holds::Name(reference), true, _) => {
                    let (kind, body) = named(
                        document,
                        &reference
                            .name
                            .into(),
                    )?;
                    copied(kind, body, slot.takes)?
                }
                // a name moves, and a hole moves within what has it
                (Holds::Name(_), false, _) | (Holds::Hole, false, true) => {
                    emptied = Some((from, left));
                    content.clone()
                }
                (Holds::Typed, true, _) => copied(*kind, content, slot.takes)?,
                // what was typed becomes an entry without a name, which both slots name
                (Holds::Typed, false, _) => part(from).unwrap_or_else(|| {
                    let name = kept.keep(*kind, content.clone());
                    let named = refer(*kind, &name);
                    kept.put(from, Some(named.clone()));
                    named
                }),
                // what holds a hole is not copied, and does not leave what has the hole
                (Holds::Nothing | Holds::Hole, ..) => return None,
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
    match stands.map(|stands| (Holds::of(stands), stands)) {
        // a hole is not pushed out, so what holds one takes nothing
        Some((Holds::Hole, _)) => return None,
        // what was typed comes out beside its card as a chip
        Some((Holds::Typed, stands)) => {
            let name = kept.keep(slot.takes, stands.clone());
            kept.lay(&list, &name, Some(slot.beside?));
        }
        // a name is replaced, and an empty slot is filled
        Some((Holds::Nothing | Holds::Name(_), _)) | None => {}
    }
    kept.put(&slot.place, Some(put));
    // a list closes up over what leaves it, so the slot is filled first
    if let Some((from, left)) = emptied {
        kept.put(from, left);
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
