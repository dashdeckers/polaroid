//! A kernel as a method: a call with no receiver in its plugin's namespace, read by its name.

use polaroid_builtins::Methods;
use polaroid_core::Kernels;
use polaroid_core::kernels::{kernel, refused};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::Result;

/// Returns a table of the kernel `utils.agg_lists`, of two kwargs, and of a plugin `off` refused.
fn kernels() -> Kernels {
    let kwargs = json!({
        "type": "object",
        "properties": {
            "list_length": { "type": "integer" },
            "aggregation": { "type": "string", "enum": ["mean", "sum"] },
        },
        "required": ["list_length"],
    });
    Kernels::new([
        kernel("utils.agg_lists", &kwargs, |_, _| Ok(lit(0))),
        refused("off", "the plugin `off` is found and not loaded"),
    ])
}

#[test]
fn a_kernel_is_a_method_in_the_namespace_of_its_plugin_with_its_kwargs_as_options() -> Result {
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
    assert_eq!(inputs, [("inputs", "/inputs", true)]);
    let options: Vec<(&str, &str, bool)> = agg
        .options
        .iter()
        .map(|option| (option.name.as_str(), option.at.as_str(), option.is_optional))
        .collect();
    let expected = [
        ("list_length", "/kwargs/list_length", false),
        ("aggregation", "/kwargs/aggregation", true),
    ];
    assert_eq!(options, expected);
    assert_eq!(agg.options[0].schema, json!({ "type": "integer" }));
    let new = json!({ "$kernel": "utils.agg_lists", "inputs": [], "kwargs": {} });
    assert_eq!(agg.call(Value::Null), new);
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
    assert_eq!(table.all().count(), built_in.len() + 1);
}
