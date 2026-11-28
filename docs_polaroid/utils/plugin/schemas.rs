//! The JSON schema of each kernel's kwargs, as the library describes it: the kwargs it reads.

use polaroid_plugin::{Kernel, KernelDescription};
use polaroid_utils::{
    AggLists,
    AggSlices,
    ApplyButterworth,
    ApplyFft,
    ApplyInterp,
    CumAggRuns,
    ZipBinary,
};
use serde_json::{Value, json};

use crate::{Result, kernel};

/// The `$schema` of every kwargs schema.
const DRAFT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Returns the JSON schema of `K`'s kwargs, as the library describes it.
fn schema<K: Kernel>() -> Value {
    KernelDescription::of::<K>().kwargs
}

/// Returns the names under `key` of `K`'s schema: its properties or the required ones.
fn names<K: Kernel>(key: &str) -> Vec<String> {
    match schema::<K>().get(key) {
        Some(Value::Object(properties)) => properties
            .keys()
            .cloned()
            .collect(),
        Some(Value::Array(required)) => required
            .iter()
            .filter_map(|name| name.as_str())
            .map(String::from)
            .collect(),
        _ => Vec::new(),
    }
}

/// Returns the `$defs` of an aggregation and of `empty`, which two kernels share.
fn statistic() -> (Value, Value) {
    let aggregation = json!({
        "type": "string",
        "enum": ["sum", "mean", "median", "min", "max", "std", "delta", "count"],
        "description":
            "A statistic a kernel computes over a selection of values, named in lower case."
    });
    let empty = json!({ "type": "string", "enum": ["null", "zero"], "description":
        "The sum of a selection of none: null, or zero as Polars has it." });
    (aggregation, empty)
}

/// Checks that `kwargs` read as `K`, give each field `K`'s schema requires, and no other field.
fn accepted<K: Kernel>(kwargs: Value) -> Result {
    let given = kwargs
        .as_object()
        .ok_or("kwargs are a dict")?;
    let properties = names::<K>("properties");
    assert!(
        given
            .keys()
            .all(|key| properties.contains(key)),
        "{}",
        K::NAME
    );
    assert!(
        names::<K>("required")
            .iter()
            .all(|name| given.contains_key(name)),
        "{}",
        K::NAME
    );
    kernel::<K>(kwargs).map(|_| ())
}

#[test]
fn the_schema_of_agg_lists_names_its_four_fields_and_the_values_of_each() {
    let (aggregation, empty) = statistic();
    let expected = json!({
        "type": "object",
        "properties": {
            "list_length": { "type": "integer", "format": "uint", "minimum": 0, "description":
                "The length of the result: a longer row is cut, and a shorter one adds nothing \
                past its end." },
            "aggregation": { "$ref": "#/$defs/Aggregation", "description":
                "The statistic of each position's values." },
            "empty": { "$ref": "#/$defs/Empty", "description": "The sum of a selection of none." },
            "strict": { "type": "boolean", "description":
                "If true, a row with values past `list_length` is refused instead of cut." }
        },
        "required": ["list_length", "aggregation", "empty", "strict"],
        "description": "Aggregates a list column position by position over the rows of a group, \
            into one list.",
        "title": "AggLists",
        "$schema": DRAFT,
        "additionalProperties": false,
        "$defs": { "Aggregation": aggregation, "Empty": empty }
    });
    assert_eq!(schema::<AggLists>(), expected);
}

#[test]
fn the_schema_of_agg_slices_takes_a_range_as_lo_hi_or_as_two_values_with_their_bounds() {
    let (aggregation, empty) = statistic();
    let number = json!({ "type": "number", "format": "double" });
    let bounded = json!({ "type": "array", "minItems": 2, "maxItems": 2,
        "prefixItems": [number, { "$ref": "#/$defs/Bound" }] });
    let expected = json!({
        "type": "object",
        "properties": {
            "aggregation": { "$ref": "#/$defs/Aggregation", "description":
                "The statistic of the selected values." },
            "slices_include": { "type": ["array", "null"], "items": { "$ref": "#/$defs/Range" },
                "description":
                "The ranges an index must be in; none given takes every index that is not NaN." },
            "slices_exclude": { "type": ["array", "null"], "items": { "$ref": "#/$defs/Range" },
                "description": "The ranges an index must not be in." },
            "empty": { "$ref": "#/$defs/Empty", "description": "The sum of a selection of none." }
        },
        "required": ["aggregation", "empty"],
        "description": "Aggregates per row the values whose paired index is in an included range \
            and no excluded one.",
        "title": "AggSlices",
        "$schema": DRAFT,
        "additionalProperties": false,
        "$defs": {
            "Aggregation": aggregation,
            "Range": {
                "anyOf": [
                    { "type": "array", "prefixItems": [bounded, bounded], "minItems": 2,
                        "maxItems": 2 },
                    { "type": "array", "prefixItems": [number, number], "minItems": 2,
                        "maxItems": 2 }
                ],
                "description": "A range from `lower` to `upper`, each a value and its bound; \
                    read from `[lo, hi]` it is closed."
            },
            "Bound": { "type": "string", "enum": ["closed", "open"], "description":
                "A bound of a range: closed takes in the value at the bound, open leaves it out." },
            "Empty": empty
        }
    });
    assert_eq!(schema::<AggSlices>(), expected);
}

#[test]
fn the_schema_of_apply_fft_makes_window_and_scaling_optional_and_takes_hann_as_a_window() {
    let window = json!({
        "type": "string",
        "enum": ["none", "hanning", "blackman", "hann"],
        "description": "A window applied to the signal before the FFT, in its periodic form; \
            `hann` reads as `hanning`."
    });
    let schema = schema::<ApplyFft>();
    assert_eq!(
        names::<ApplyFft>("properties"),
        [
            "sample_rate",
            "window",
            "scaling"
        ]
    );
    assert_eq!(names::<ApplyFft>("required"), ["sample_rate"]);
    assert_eq!(schema.pointer("/$defs/Window"), Some(&window));
    let optional = json!([{ "$ref": "#/$defs/Window" }, { "type": "null" }]);
    assert_eq!(schema.pointer("/properties/window/anyOf"), Some(&optional));
}

#[test]
fn the_schema_of_every_kernel_allows_no_other_field() {
    let closed = [
        schema::<AggLists>(),
        schema::<AggSlices>(),
        schema::<ApplyButterworth>(),
        schema::<ApplyFft>(),
        schema::<ApplyInterp>(),
        schema::<CumAggRuns>(),
        schema::<ZipBinary>(),
    ]
    .map(|schema| schema.get("additionalProperties") == Some(&Value::Bool(false)));
    assert_eq!(closed, [true; 7]);
}

#[test]
fn the_schema_of_every_other_kernel_names_its_fields_and_requires_those_not_optional() {
    let butterworth = [
        "sample_rate",
        "min_freq",
        "max_freq",
        "filter_order",
    ];
    assert_eq!(names::<ApplyButterworth>("properties"), butterworth);
    assert_eq!(names::<ApplyButterworth>("required"), ["sample_rate"]);
    assert_eq!(names::<ApplyInterp>("properties"), ["strict"]);
    assert_eq!(names::<ApplyInterp>("required"), ["strict"]);
    assert_eq!(
        names::<CumAggRuns>("properties"),
        ["aggregation", "outside"]
    );
    assert_eq!(names::<CumAggRuns>("required"), ["aggregation", "outside"]);
    assert_eq!(names::<ZipBinary>("properties"), ["op"]);
    assert_eq!(names::<ZipBinary>("required"), ["op"]);
}

#[test]
fn the_kwargs_each_kernel_reads_give_what_its_schema_requires_and_no_field_it_lacks() -> Result {
    let lists = json!({ "list_length": 4, "aggregation": "max", "empty": "null", "strict": false });
    let slices = json!({
        "aggregation": "mean",
        "slices_include": [[2.0, 9.0], [[10.0, "open"], [12.0, "closed"]]],
        "slices_exclude": null,
        "empty": "zero"
    });
    let filter = json!({ "sample_rate": 100, "min_freq": 1, "max_freq": 20.0, "filter_order": 1 });
    accepted::<AggLists>(lists)?;
    accepted::<AggSlices>(slices)?;
    accepted::<ApplyButterworth>(filter)?;
    accepted::<ApplyFft>(json!({ "sample_rate": 100.0, "window": "hann", "scaling": null }))?;
    accepted::<ApplyInterp>(json!({ "strict": true }))?;
    accepted::<CumAggRuns>(json!({ "aggregation": "sum", "outside": "zero" }))?;
    accepted::<ZipBinary>(json!({ "op": "sub" }))
}
