//! The control of a place: what its schema and the value it holds say is drawn there.

use polaroid_core::names::reference;
use polaroid_core::schema::{is_expr, json_type, open};
use serde_json::Value;

use crate::choice::{choices, is_tagged};
use crate::field::{Control, Format};
use crate::number::Number;
use crate::schema::start;

/// Returns the control of a place of the schema `site` that holds `held`.
pub(crate) fn control(
    defs: &Value,
    site: &Value,
    held: &Value,
) -> Control {
    if reference(held).is_some() {
        return Control::Name;
    }
    if is_expr(defs, site) {
        return Control::Expression;
    }
    let schema = open(defs, site);
    match choices(defs, schema) {
        offered if offered.is_empty() => {}
        offered if is_tagged(&offered) => return Control::Variant(offered),
        offered => return Control::Choice(offered),
    }
    let items = &schema["items"];
    let ticks = choices(defs, open(defs, items));
    match json_type(schema) {
        "boolean" => Control::Flag,
        "integer" | "number" => Control::Number(Number::of(schema)),
        "string" => Control::Text(Format::of(schema)),
        "array" if schema["prefixItems"].is_array() => Control::Tuple,
        "array" if !ticks.is_empty() && !is_tagged(&ticks) => Control::Ticks(ticks),
        "array" => Control::List(start(defs, items)),
        "object" if schema["properties"].is_object() => Control::Object,
        "object" => Control::Map(start(defs, &schema["additionalProperties"])),
        _ => Control::Json,
    }
}
