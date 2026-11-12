//! A kernel call refused, a table that says why a plugin is not loaded, and a file saved as is.

use polaroid_core::{Document, Kernels, Stage, State};
use polaroid_library::{Plugin, kernels};
use serde_json::{Value, json};

use super::{call, checked, node, utils};
use crate::{ANOTHER_POLARS, Result, Scratch, UTILS};

/// Returns the stage, the pointer and the reason of the fault of the node `id`.
fn fault(
    pipeline: &polaroid_core::Pipeline,
    id: &str,
) -> Option<(Stage, Option<String>, String)> {
    match &pipeline
        .node(&id.into())?
        .state
    {
        State::Faulty(fault) => {
            let at = fault
                .at
                .as_ref()
                .map(|at| {
                    at.as_str()
                        .to_owned()
                });
            Some((fault.stage, at, fault.why.clone()))
        }
        _ => None,
    }
}

/// Returns the fault of a `group_by` that aggregates with `agg`, checked with `table`.
fn refused(
    table: &Kernels,
    agg: Value,
) -> Result<Option<(Stage, Option<String>, String)>> {
    let pipeline = checked(
        table,
        json!({ "nodes": [
        { "id": "rows", "block": "frame" },
        node("g", "group_by", "rows", json!({ "by": [{ "Column": "key" }], "aggs": [agg] })),
    ] }),
    )?;
    Ok(fault(&pipeline, "g"))
}

#[test]
fn kwargs_that_do_not_fit_the_described_schema_are_refused_at_the_place_of_the_call() -> Result {
    let (_scratch, table) = utils()?;
    let lists = |kwargs: Value| call("agg_lists", &["signal"], kwargs);
    let at = Some("/aggs/0".to_owned());
    let cases = [
        (
            call("nope", &["signal"], json!({})),
            "no kernel is called 'utils.nope'",
        ),
        (
            lists(json!({ "list_length": 4, "aggregation": "mean", "strict": true })),
            "`utils.agg_lists` takes `empty`, which is not given",
        ),
        (
            lists(
                json!({ "list_length": 4, "aggregation": "mean", "empty": "null", "strict": true,
            "lenght": 4 }),
            ),
            "`utils.agg_lists` takes no `lenght`",
        ),
        (
            lists(
                json!({ "list_length": "four", "aggregation": "mean", "empty": "null",
            "strict": true }),
            ),
            "`utils.agg_lists`: `list_length` is the text \"four\", where a number is taken",
        ),
    ];
    for (agg, why) in cases {
        assert_eq!(
            refused(&table, agg)?,
            Some((Stage::Args, at.clone(), why.to_owned()))
        );
    }
    Ok(())
}

#[test]
fn a_value_the_schema_alone_does_not_refuse_is_refused_by_the_kernel_at_the_columns_step() -> Result
{
    let (_scratch, table) = utils()?;
    let kwargs = json!({ "list_length": 4, "aggregation": "avg", "empty": "null", "strict": true });
    let found = refused(&table, call("agg_lists", &["signal"], kwargs))?;
    let (stage, at, why) = found.ok_or("the node is faulty")?;
    assert_eq!((stage, at), (Stage::Columns, None));
    assert!(
        why.contains("kwargs refused: aggregation: decoding error: unknown variant `avg`"),
        "{why}"
    );
    Ok(())
}

#[test]
fn a_plugin_not_loaded_refused_when_loaded_or_refused_when_found_says_why_at_the_call() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    scratch.install("first/plugins/another_polars", ANOTHER_POLARS)?;
    scratch.write("first/plugins/empty/README", "no library")?;
    let found = scratch.find();
    let loads: Vec<_> = found
        .plugins
        .iter()
        .filter(|plugin| plugin.name() == "another_polars")
        .map(Plugin::load)
        .collect();
    let table = kernels(&found, &loads);
    let built = format!(
        "was built with Polars 0.54.0, and polaroid uses Polars {}",
        polars::VERSION
    );
    let cases = [
        ("utils", "is found and not loaded".to_owned()),
        ("another_polars", built),
        (
            "empty",
            "has no library: a plugin directory has one `.so` file".to_owned(),
        ),
    ];
    for (plugin, why) in cases {
        let agg = json!({ "$kernel": format!("{plugin}.any"), "inputs": [] });
        let why = format!("`{plugin}.any`: the plugin `{plugin}` {why}");
        let at = Some("/aggs/0".to_owned());
        assert_eq!(refused(&table, agg)?, Some((Stage::Args, at, why)));
    }
    Ok(())
}

#[test]
fn the_table_lists_each_kernel_of_a_loaded_plugin_as_plugin_dot_kernel_made_whole() -> Result {
    let (_scratch, table) = utils()?;
    let names: Vec<&str> = table
        .list()
        .map(|(name, _)| name)
        .collect();
    let expected = [
        "utils.agg_lists",
        "utils.agg_slices",
        "utils.apply_butterworth",
        "utils.apply_fft",
        "utils.apply_interp",
        "utils.cum_agg_runs",
        "utils.zip_binary",
    ];
    assert_eq!(names, expected);
    let lists = table
        .list()
        .find_map(|(name, schema)| (name == "utils.agg_lists").then_some(schema))
        .ok_or("utils lists agg_lists")??;
    assert_eq!(lists.get("$defs"), None);
    assert_eq!(lists["properties"]["aggregation"]["type"], "string");
    Ok(())
}

#[test]
fn a_pipeline_file_with_a_kernel_call_is_saved_as_written_with_no_path_bytes_or_flags() -> Result {
    let (scratch, table) = utils()?;
    let kwargs =
        json!({ "list_length": 16, "aggregation": "mean", "empty": "null", "strict": true });
    let file = json!({
        "polars": polars::VERSION,
        "nodes": [
            { "id": "rows", "block": "frame", "args": {} },
            node("g", "group_by", "rows", json!({ "by": [{ "Column": "key" }],
                "aggs": [call("agg_lists", &["signal"], kwargs)] })),
        ],
        "outputs": [],
    });
    let (written, saved) = (scratch.path("written.json"), scratch.path("saved.json"));
    std::fs::write(&written, serde_json::to_string_pretty(&file)?)?;
    let document = Document::load(&written)?;
    let resolved = super::checked(&table, file.clone())?;
    let args = resolved
        .node(&"g".into())
        .and_then(|node| node.args.clone())
        .unwrap_or_default();
    assert!(
        args.to_string()
            .contains("FfiPlugin"),
        "the check reads Polars' own call"
    );
    document.save(&saved)?;
    let text = std::fs::read_to_string(&saved)?;
    assert_eq!(serde_json::from_str::<Value>(&text)?, file);
    for machine in [
        "FfiPlugin",
        "flags",
        "polaroid_utils",
        "check_lengths",
    ] {
        assert!(!text.contains(machine), "{machine}");
    }
    Ok(())
}
