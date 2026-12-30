//! A kernel as a method: a call with no receiver in its plugin's namespace, read by its name.

use polaroid_builtins::Methods;
use polaroid_core::Kernels;
use polaroid_core::kernels::{kernel, refused};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::Result;

/// Returns the kwargs schema of `utils.agg_lists` as the utils tests pin it, without its texts.
fn agg_lists() -> Value {
    let statistic = [
        "sum", "mean", "median", "min", "max", "std", "delta", "count",
    ];
    json!({
        "type": "object",
        "properties": {
            "list_length": { "type": "integer", "format": "uint", "minimum": 0 },
            "aggregation": { "$ref": "#/$defs/Aggregation" },
            "empty": { "$ref": "#/$defs/Empty" },
            "strict": { "type": "boolean" },
        },
        "required": ["list_length", "aggregation", "empty", "strict"],
        "additionalProperties": false,
        "$defs": {
            "Aggregation": { "type": "string", "enum": statistic },
            "Empty": { "type": "string", "enum": ["null", "zero"] },
        },
    })
}

/// Returns a table of `utils.agg_lists`, `t.loose` of a kwarg not required, and `off` refused.
pub(super) fn kernels() -> Kernels {
    let loose = json!({ "type": "object", "properties": { "n": { "type": "integer" } } });
    Kernels::new([
        kernel("utils.agg_lists", &["list_column"], &agg_lists(), |_, _| {
            Ok(lit(0))
        }),
        kernel("t.loose", &[], &loose, |_, _| Ok(lit(0))),
        refused("off", "the plugin `off` is found and not loaded"),
    ])
}

#[test]
fn a_kernel_is_a_method_in_the_namespace_of_its_plugin_with_its_inputs_and_its_kwargs_by_name()
-> Result {
    let methods = Methods::new(&kernels());
    let agg = methods
        .find("utils", "agg_lists", false)
        .ok_or("no kernel")?;
    assert_eq!((agg.variant.clone(), agg.receiver.clone()), (None, None));
    let inputs: Vec<(&str, &str, bool)> = agg
        .inputs
        .iter()
        .map(|input| (input.name.as_str(), input.at.as_str(), input.is_variadic))
        .collect();
    assert_eq!(inputs, [("list_column", "/inputs/0", false)]);
    let options: Vec<(&str, &str, bool)> = agg
        .options
        .iter()
        .map(|option| (option.name.as_str(), option.at.as_str(), option.is_optional))
        .collect();
    let expected = [
        ("list_length", "/kwargs/list_length", false),
        ("aggregation", "/kwargs/aggregation", false),
        ("empty", "/kwargs/empty", false),
        ("strict", "/kwargs/strict", false),
    ];
    assert_eq!(options, expected);
    let loose = methods
        .find("t", "loose", false)
        .and_then(|loose| {
            loose
                .options
                .first()
        })
        .ok_or("no kwarg")?;
    assert!(loose.is_optional);
    let new = json!({ "$kernel": "utils.agg_lists", "inputs": [null], "kwargs": {} });
    assert_eq!(agg.call(Value::Null), new);
    Ok(())
}

#[test]
fn a_kwargs_schema_carries_the_defs_it_refers_to() -> Result {
    let methods = Methods::new(&kernels());
    let aggregation = methods
        .find("utils", "agg_lists", false)
        .and_then(|agg| agg.options.get(1))
        .ok_or("no kwarg")?;
    let reference = aggregation.schema["$ref"]
        .as_str()
        .and_then(|at| at.strip_prefix('#'))
        .ok_or("no reference")?;
    let named = aggregation
        .schema
        .pointer(reference)
        .ok_or("the reference names nothing in the kwarg's schema")?;
    assert_eq!(named, &agg_lists()["$defs"]["Aggregation"]);
    Ok(())
}

#[test]
fn a_kernel_call_is_read_by_its_name_whatever_its_inputs_and_kwargs() -> Result {
    let methods = Methods::new(&kernels());
    let agg = methods
        .find("utils", "agg_lists", false)
        .ok_or("no kernel")?;
    let call = json!({
        "$kernel": "utils.agg_lists",
        "inputs": [{ "Column": "values" }],
        "kwargs": { "list_length": 4 },
    });
    assert_eq!(methods.read(&call), Some(agg));
    let other = json!({ "$kernel": "utils.other", "inputs": [], "kwargs": {} });
    let off = json!({ "$kernel": "off.any", "inputs": [], "kwargs": {} });
    assert_eq!((methods.read(&other), methods.read(&off)), (None, None));
    assert_eq!(Methods::default().read(&call), None);
    Ok(())
}

#[test]
fn the_built_in_methods_are_the_same_whatever_kernels_are_added() {
    let table = Methods::new(&kernels());
    let built_in: Vec<_> = Methods::default()
        .all()
        .cloned()
        .collect();
    let first: Vec<_> = table
        .all()
        .take(built_in.len())
        .cloned()
        .collect();
    assert_eq!(first, built_in);
    assert_eq!(table.all().count(), built_in.len() + 2);
}
