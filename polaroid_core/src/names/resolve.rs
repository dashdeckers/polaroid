//! Resolving the args of a node, what its `with` gives, and the holes of a function alone.

use indexmap::IndexMap;
use serde_json::Value;

use super::cast::cast;
use super::given::Given;
use super::holes::{holes_in, holes_of, object};
use super::swap::{Scope, Trail, swap};
use super::{Kind, Reference, has_reference, key, lifted, reference};
use crate::document::{Document, Node};
use crate::fault::{Fault, Pointer, Stage};
use crate::id::{Name, NodeId};
use crate::kernels::Kernels;

/// Returns the args of `node` at the path `id` with names swapped in, holes filled, and casts made.
pub fn resolve(
    document: &Document,
    kernels: &Kernels,
    id: &NodeId,
    node: &Node,
    schema: &Value,
    defs: &Value,
    above: Option<&Given>,
) -> Result<Value, Fault> {
    let open: Vec<&str> = holes_in(&node.args)
        .chain(holes_in(&node.enabled))
        .collect();
    if let Some(entry) = node
        .with
        .keys()
        .find(|entry| !open.contains(&entry.as_str()))
    {
        let why = format!("`{id}` takes no `{entry}`");
        return Err(Fault::new(Stage::Args, why));
    }
    let given = given(document, kernels, id, node, above);
    resolved(document, kernels, &given, above, &node.args, schema, defs)
}

/// Returns `value` of a node as `resolve` returns its args, its holes filled by `given` or `above`.
pub(crate) fn resolved(
    document: &Document,
    kernels: &Kernels,
    given: &Given,
    above: Option<&Given>,
    value: &Value,
    schema: &Value,
    defs: &Value,
) -> Result<Value, Fault> {
    let mut value = value.clone();
    let scope = Scope::Node(given, above);
    settled(
        &mut value,
        document,
        kernels,
        scope,
        &mut Trail::default(),
        schema,
        defs,
    )?;
    Ok(value)
}

/// Swaps each outermost reference in `value`, and casts what it names by its place in `schema`.
pub(super) fn settled(
    value: &mut Value,
    document: &Document,
    kernels: &Kernels,
    scope: Scope,
    trail: &mut Trail,
    schema: &Value,
    defs: &Value,
) -> Result<(), Fault> {
    outermost(value, &"".into(), &mut |value, at| {
        let named =
            reference(value).map(|reference| (reference.kind, described(&reference, scope)));
        swap(value, document, kernels, scope, trail)?;
        match named {
            _ if has_reference(value) => Ok(()),
            Some((Kind::Expression | Kind::Kernel, named)) => cast(value, &named, at, schema, defs),
            Some((Kind::Hole, named)) if value.is_object() => cast(value, &named, at, schema, defs),
            _ => Ok(()),
        }
    })
}

/// Names `reference` in a reason, with the use that gives it where the node does not.
fn described(
    reference: &Reference,
    scope: Scope,
) -> String {
    match (reference.kind, scope) {
        (Kind::Expression | Kind::Kernel, _) => format!("`{}`", reference.name),
        (_, Scope::Node(own, Some(above)))
            if !own
                .holes
                .contains_key(reference.name) =>
        {
            format!("`{reference}`, given by `{}`,", above.by)
        }
        _ => format!("`{reference}`"),
    }
}

/// Returns what the `with` of `node` at the path `id` gives; `above` fills the holes in it.
pub fn given(
    document: &Document,
    kernels: &Kernels,
    id: &NodeId,
    node: &Node,
    above: Option<&Given>,
) -> Given {
    let none = Given {
        by: id.clone(),
        holes: IndexMap::new(),
    };
    let scope = match above {
        Some(above) => Scope::Node(&none, Some(above)),
        None => Scope::Outside,
    };
    let mut trail = Trail::default();
    let holes = node
        .with
        .iter()
        .map(|(hole, given)| {
            let mut given = given.clone();
            let resolved = swap(&mut given, document, kernels, scope, &mut trail);
            (hole.clone(), resolved.map(|()| given))
        })
        .collect();
    Given { holes, ..none }
}

/// Returns the holes of the function `name` as the JSON schema of an object, checking it alone.
pub fn holes(
    document: &Document,
    kernels: &Kernels,
    name: &Name,
) -> Result<Value, Fault> {
    let body = document
        .expressions
        .get(name)
        .ok_or_else(|| Fault::new(Stage::Args, format!("no expression is called '{name}'")))?;
    let mut trail = Trail::default();
    trail
        .chain
        .push(name.to_string());
    outermost(&mut body.clone(), &"".into(), &mut |value, _| {
        swap(value, document, kernels, Scope::Alone, &mut trail)
    })?;
    let holes =
        holes_of(document, kernels, name.as_str(), &mut Vec::new()).map_err(|(at, why)| Fault {
            at: Some(at),
            ..Fault::new(Stage::Args, why)
        })?;
    Ok(object(&holes))
}

/// Checks `value` at `at` with its holes left open: every name it uses is there, every call whole.
pub(crate) fn alone(
    document: &Document,
    kernels: &Kernels,
    value: &Value,
    at: &Pointer,
) -> Result<(), Fault> {
    outermost(&mut value.clone(), at, &mut |value, _| {
        swap(
            value,
            document,
            kernels,
            Scope::Alone,
            &mut Trail::default(),
        )
    })
}

/// Calls `visit` on each outermost reference in `value`, and turns its refusal into a fault there.
fn outermost(
    value: &mut Value,
    at: &Pointer,
    visit: &mut impl FnMut(&mut Value, &Pointer) -> Result<(), String>,
) -> Result<(), Fault> {
    if lifted(value).is_some() || key(value).is_some() {
        return visit(value, at).map_err(|why| Fault {
            at: Some(at.clone()),
            ..Fault::new(Stage::Args, why)
        });
    }
    match value {
        Value::Array(items) => items
            .iter_mut()
            .enumerate()
            .try_for_each(|(row, item)| outermost(item, &at.join(&row.to_string()), visit)),
        Value::Object(fields) => fields
            .iter_mut()
            .try_for_each(|(key, field)| outermost(field, &at.join(key), visit)),
        _ => Ok(()),
    }
}
