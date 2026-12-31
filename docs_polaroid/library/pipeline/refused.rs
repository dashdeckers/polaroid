//! A kernel's call refused: kwargs that do not fit, or a plugin that cannot be called, and why.

use polaroid_core::{Kernels, Stage, State};
use polaroid_library::{Load, kernels};
use serde_json::{Value, json};

use super::{call, checked, node, utils};
use crate::groups::keep;
use crate::{ANOTHER_POLARS, Result, Scratch, UTILS, loaded};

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
            "the plugin `utils` has no function `nope`",
        ),
        (
            call("agg_lists", &[], json!({})),
            "`utils.agg_lists` takes `list_column`, which is not given",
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

/// The reason of finding for a plugin directory with neither a library nor groups.
const NO_LIBRARY: &str = "has no library and no groups: a plugin directory has one `.so` file, a directory `groups`, or both";

#[test]
fn a_plugin_not_loaded_refused_when_loaded_or_refused_when_found_says_why_at_the_call() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    scratch.install("first/plugins/another_polars", ANOTHER_POLARS)?;
    scratch.write("first/plugins/empty/README", "no library")?;
    scratch.write("first/plugins/twice/README", "no library")?;
    scratch.install("second/plugins/twice", UTILS)?;
    let found = scratch.find();
    let plugins: Vec<_> = found
        .plugins
        .into_iter()
        .map(|plugin| {
            let load = match plugin.name() {
                "utils" => Load::Waits(crate::refused(
                    plugin
                        .directory()
                        .to_path_buf(),
                    "waits for a person",
                    Some("utils"),
                )),
                _ => plugin
                    .load()
                    .map_or_else(Load::Refused, Load::Loaded),
            };
            (plugin, load)
        })
        .collect();
    let table = kernels(&plugins, &found.refused);
    let built = format!(
        "was built with Polars 0.54.0, and polaroid uses Polars {}",
        polars::VERSION
    );
    let cases = [
        ("utils", "waits for a person".to_owned()),
        ("another_polars", built),
        ("empty", NO_LIBRARY.to_owned()),
        ("twice", NO_LIBRARY.to_owned()),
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
fn a_plugin_of_groups_alone_that_takes_the_name_of_an_installed_one_is_named_at_a_call_of_a_kernel()
-> Result {
    let scratch = Scratch::new()?;
    scratch.write("first/plugins/utils/groups/keep.json", keep().to_string())?;
    scratch.install("second/plugins/utils", UTILS)?;
    let found = scratch.find();
    let table = kernels(&loaded(found.plugins), &found.refused);
    let first = scratch.path("first/plugins/utils");
    let why = format!(
        "`utils.agg_lists`: the plugin `utils` has no library in `{}`",
        first.display()
    );
    let agg = call("agg_lists", &["signal"], json!({}));
    let at = Some("/aggs/0".to_owned());
    assert_eq!(refused(&table, agg)?, Some((Stage::Args, at, why)));
    let taken = format!(
        "is not used: the name `utils` is taken by `{}`",
        first.display()
    );
    let second = crate::refused(scratch.path("second/plugins/utils"), &taken, Some("utils"));
    assert_eq!(found.refused, [second]);
    Ok(())
}
