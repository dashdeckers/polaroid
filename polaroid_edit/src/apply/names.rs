//! Expressions, values and groups renamed, and moved in their list.

use indexmap::IndexMap;
use polaroid_core::{Document, Name};

use super::put::put;
use crate::edit::Came;
use crate::file::names;
use crate::place::{List, Place, Root};
use crate::questions::uses;
use crate::ui::kept;

/// Gives the expression, value or group `from` the name `to`, everywhere it is named.
pub(crate) fn rename(
    document: &mut Document,
    from: &Name,
    to: &Name,
) -> Result<Came, String> {
    if from == to {
        return Ok(Came::default());
    }
    let others = names(document).filter(|name| *name != from);
    if let Some(why) = Name::refused(others.chain([to])) {
        return Err(why);
    }
    let inner = document
        .groups
        .get(from)
        .map(|group| group.nodes.len());
    // an entry that names itself is found under its old name, so the entry is renamed last
    for (user, key) in uses(document, from) {
        let name = Place {
            at: user.at.join(key),
            root: user.root,
        };
        match &name.root {
            Root::Node(spot) if key == "block" => {
                spot.node_mut(document)?
                    .block = to.to_string()
            }
            _ => {
                put(document, &name, Some(to.as_str().into()))?;
            }
        }
    }
    let is_found = renamed(&mut document.expressions, from, to)
        || renamed(&mut document.values, from, to)
        || renamed(&mut document.groups, from, to);
    if !is_found {
        return Err(nothing(from));
    }
    kept(&mut document.ui, from.as_str(), Some(to.as_str()));
    let mut came = Came::default();
    if let Some(inner) = inner {
        let (from, to) = (List::Group(from.clone()), List::Group(to.clone()));
        came = Came::from(&to, &from, (0..inner).map(Some));
        came.nodes
            .insert(from, Vec::new());
    }
    came.names
        .push((from.clone(), to.clone()));
    Ok(came)
}

/// Moves the expression, value or group `name` to the place `to` of its list, the last at most.
pub(super) fn order(
    document: &mut Document,
    name: &Name,
    to: usize,
) -> Result<Came, String> {
    let is_found = placed(&mut document.expressions, name, to)
        || placed(&mut document.values, name, to)
        || placed(&mut document.groups, name, to);
    match is_found {
        true => Ok(Came::default()),
        false => Err(nothing(name)),
    }
}

/// Says that the file has no expression, value or group `name`.
fn nothing(name: &Name) -> String {
    format!("the file has nothing called `{name}`")
}

/// Gives the entry `from` of `named` the name `to` where it stands, and says if it was there.
fn renamed<T>(
    named: &mut IndexMap<Name, T>,
    from: &Name,
    to: &Name,
) -> bool {
    let Some((at, _, entry)) = named.shift_remove_full(from) else {
        return false;
    };
    named.shift_insert(at, to.clone(), entry);
    true
}

/// Moves the entry `name` of `named` to the place `to`, the last at most, and says if it was there.
fn placed<T>(
    named: &mut IndexMap<Name, T>,
    name: &Name,
    to: usize,
) -> bool {
    let Some(from) = named.get_index_of(name) else {
        return false;
    };
    named.move_index(
        from,
        to.min(
            named
                .len()
                .saturating_sub(1),
        ),
    );
    true
}
