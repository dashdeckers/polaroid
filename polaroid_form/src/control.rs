//! The control of a place: what its schema and the value it holds say is drawn there.

use std::sync::{Arc, LazyLock};

use polaroid_core::names::reference;
use polaroid_core::schema::{is_expr, json_type};
use serde_json::Value;

use crate::choice::{choices, is_tagged};
use crate::field::{Choice, Control, Format};
use crate::kind::{arms, columns, fits, kind, says_nothing};
use crate::number::Number;
use crate::pair::pair;
use crate::schema::{drawn, start};

/// The kinds offered where anything may stand, made once.
static KINDS: LazyLock<Arc<[Choice]>> =
    LazyLock::new(|| kinds(&Value::Null, &arms(&Value::Bool(true))));

/// Returns the kind that each of `arms` offers.
fn kinds(
    defs: &Value,
    arms: &[&Value],
) -> Arc<[Choice]> {
    arms.iter()
        .map(|arm| kind(defs, arm))
        .collect()
}

/// Returns the control of a place of the schema `site` that holds `held`, and its parts' schema.
pub(crate) fn control<'a>(
    defs: &'a Value,
    site: &'a Value,
    held: &Value,
) -> (Control, &'a Value) {
    let schema = drawn(defs, site);
    if reference(held).is_some() {
        return (Control::Name, schema);
    }
    if is_expr(defs, site) {
        return (Control::Expression, schema);
    }
    match &arms(schema)[..] {
        [] => (plain(defs, schema, held), schema),
        arms => {
            // every place that takes anything offers the same kinds, and a long list has many
            let kinds = match says_nothing(schema) {
                true => Arc::clone(&KINDS),
                false => kinds(defs, arms),
            };
            let Some((at, arm)) = arms
                .iter()
                .enumerate()
                .find(|(_, arm)| fits(defs, arm, held))
            else {
                return (Control::Kind(kinds, None), schema);
            };
            let (held, schema) = control(defs, arm, held);
            (Control::Kind(kinds, Some((at, Box::new(held)))), schema)
        }
    }
}

/// Returns the control of a place whose schema is of one kind.
fn plain(
    defs: &Value,
    schema: &Value,
    held: &Value,
) -> Control {
    match choices(defs, schema) {
        offered if offered.is_empty() => {}
        offered if is_tagged(&offered) => return Control::Variant(offered),
        offered => return Control::Choice(offered),
    }
    let items = &schema["items"];
    let ticks = choices(defs, drawn(defs, items));
    let columns = columns(held).filter(|_| says_nothing(items));
    match (json_type(schema), columns) {
        ("boolean", _) => Control::Flag,
        ("integer" | "number", _) => Control::Number(Number::of(schema)),
        ("string", _) => Control::Text(Format::of(schema)),
        ("array", _) if schema["prefixItems"].is_array() => {
            pair(defs, schema).unwrap_or(Control::Tuple)
        }
        ("array", _) if !ticks.is_empty() && !is_tagged(&ticks) => Control::Ticks(ticks),
        ("array", Some(columns)) => Control::Grid(columns),
        ("array", None) => Control::List(start(defs, items)),
        ("object", _) if schema["properties"].is_object() => Control::Object,
        ("object", _) => Control::Map(start(defs, &schema["additionalProperties"])),
        _ => Control::Json,
    }
}
