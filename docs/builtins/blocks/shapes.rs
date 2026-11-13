//! The blocks of shapes: unnest of structs, explode of lists, and unpivot of columns into rows.

use polaroid_builtins::{Explode, Unnest, Unpivot};
use polaroid_core::{FrameId, Refusal, Stage};
use serde_json::{Value, json};

use crate::{
    Result,
    checked,
    node,
    numbers_or_nulls,
    read_and_planned,
    refused,
    streamed,
    table,
    texts,
};

/// Returns the column `l` of the lists `[1, 2]`, `[]` and null, each exploded by `args`.
fn exploded(args: Value) -> Result<Vec<Option<i64>>> {
    let rows = table(json!({ "id": [1, 2, 3], "l": [[1, 2], [], null] }))?;
    numbers_or_nulls(&read_and_planned::<Explode, 1>(args, [&rows])?, "l")
}

#[test]
fn unnest_puts_the_fields_of_a_struct_in_its_place_and_none_is_every_struct() -> Result {
    let rows = table(json!({
        "id": [1],
        "point": [{ "x": 1, "y": 2 }],
        "size": [{ "w": 3 }],
    }))?;
    let every = read_and_planned::<Unnest, 1>(json!({}), [&rows])?;
    assert_eq!(every.get_column_names(), ["id", "x", "y", "w"]);
    let point = json!({ "columns": [{ "Column": "point" }], "separator": "." });
    let point = read_and_planned::<Unnest, 1>(point, [&rows])?;
    assert_eq!(
        point.get_column_names(),
        [
            "id", "point.x", "point.y", "size"
        ]
    );
    // an empty list is no struct, and the frame is handed on
    let none = read_and_planned::<Unnest, 1>(json!({ "columns": [] }), [&rows])?;
    assert!(none.equals(&rows));
    Ok(())
}

#[test]
fn two_structs_with_a_field_of_one_name_check_with_one_column_and_fail_at_the_run() -> Result {
    let rows = json!({ "rows": { "a": [{ "x": 1 }], "b": [{ "x": 2 }] } });
    let pipeline = checked(json!([
        node("rows", "table", json!([]), rows),
        node("both", "unnest", json!(["rows/frame"]), json!({})),
    ]))?;
    let frame = FrameId::new("both".into(), "frame");
    let columns = pipeline.columns(&frame)?;
    assert_eq!(
        columns
            .iter_names()
            .collect::<Vec<_>>(),
        ["x"]
    );
    let plan = pipeline
        .plans(&[frame])
        .into_iter()
        .next()
        .ok_or("no plan")??;
    let why = "duplicate: could not create a new DataFrame: column with name 'x' has more than \
               one occurrence";
    assert_eq!(
        streamed(plan)
            .map_err(|error| error.to_string())
            .err()
            .as_deref(),
        Some(why)
    );
    Ok(())
}

#[test]
fn explode_makes_a_row_of_each_element_and_a_null_row_of_a_null_or_an_empty_list() -> Result {
    let args = json!({ "columns": [{ "Column": "l" }] });
    assert_eq!(exploded(args)?, [Some(1), Some(2), None, None]);
    Ok(())
}

#[test]
fn explode_drops_an_empty_list_or_a_null_when_its_options_say_so_and_one_flag_may_be_left_out()
-> Result {
    let l = json!([{ "Column": "l" }]);
    let neither =
        json!({ "columns": l, "options": { "empty_as_null": false, "keep_nulls": false } });
    assert_eq!(exploded(neither)?, [Some(1), Some(2)]);
    let empty = json!({ "columns": l, "options": { "empty_as_null": false } });
    assert_eq!(exploded(empty)?, [Some(1), Some(2), None]);
    Ok(())
}

#[test]
fn explode_with_no_columns_is_a_fault_of_polars_at_stage_columns() -> Result {
    let rows = json!({ "rows": { "l": [[1]] } });
    let pipeline = checked(json!([
        node("rows", "table", json!([]), rows),
        node(
            "block",
            "explode",
            json!(["rows/frame"]),
            json!({ "columns": [] })
        ),
    ]))?;
    let faults: Vec<_> = pipeline
        .faults()
        .map(|fault| {
            (
                fault.stage,
                fault
                    .why
                    .lines()
                    .next()
                    .map(str::to_owned),
            )
        })
        .collect();
    let why = "Polars cannot tell its columns: no columns provided in explode".to_owned();
    assert_eq!(faults, [(Stage::Columns, Some(why))]);
    Ok(())
}

#[test]
fn unpivot_with_no_on_stacks_every_column_not_in_index() -> Result {
    let rows = table(json!({ "id": [1], "a": [2], "b": [3] }))?;
    let id = json!([{ "Column": "id" }]);
    let long = read_and_planned::<Unpivot, 1>(json!({ "index": id }), [&rows])?;
    assert_eq!(long.get_column_names(), ["id", "variable", "value"]);
    assert_eq!(texts(&long, "variable")?, ["a", "b"]);
    // an empty `on` stacks none, and with no index only the names and the values are left
    let none = read_and_planned::<Unpivot, 1>(json!({ "on": [], "index": id }), [&rows])?;
    assert_eq!(none.height(), 0);
    let on = json!({ "on": [{ "Column": "a" }, { "Column": "b" }] });
    let bare = read_and_planned::<Unpivot, 1>(on, [&rows])?;
    assert_eq!(bare.get_column_names(), ["variable", "value"]);
    Ok(())
}

#[test]
fn unpivot_stacks_on_in_the_order_given_or_in_the_frames_once_a_selector_is_in_it() -> Result {
    let rows = table(json!({ "id": [1], "a": [2], "b": [3], "c": [4] }))?;
    let stacked = |on: Value| -> Result<Vec<String>> {
        let args = json!({ "on": on, "index": [{ "Column": "id" }] });
        texts(&read_and_planned::<Unpivot, 1>(args, [&rows])?, "variable")
    };
    let cb = json!([{ "Column": "c" }, { "Column": "b" }]);
    assert_eq!(stacked(cb)?, ["c", "b"]);
    // as in Python, the names and the selector are joined into one selector of the frame's order
    let a = json!({ "Selector": { "Matches": "^a$" } });
    let cab = json!([{ "Column": "c" }, a, { "Column": "b" }]);
    assert_eq!(stacked(cab)?, ["a", "b", "c"]);
    Ok(())
}

#[test]
fn unpivot_refuses_one_name_for_the_column_of_names_and_the_column_of_values() -> Result {
    let why = "the column of names and the column of values need two names";
    let one = Some(Refusal::at("/value_name", why));
    assert_eq!(
        refused::<Unpivot>(json!({ "value_name": "variable" }))?,
        one
    );
    let named = json!({ "variable_name": "x", "value_name": "x" });
    assert_eq!(refused::<Unpivot>(named)?, one);
    Ok(())
}

#[test]
fn a_name_of_unpivot_that_an_index_column_has_is_a_fault_of_polars_at_stage_columns() -> Result {
    let rows = json!({ "rows": { "id": [1], "a": [2] } });
    let args = json!({ "index": [{ "Column": "id" }], "variable_name": "id" });
    let pipeline = checked(json!([
        node("rows", "table", json!([]), rows),
        node("block", "unpivot", json!(["rows/frame"]), args),
    ]))?;
    let stages: Vec<Stage> = pipeline
        .faults()
        .map(|fault| fault.stage)
        .collect();
    assert_eq!(stages, [Stage::Columns]);
    Ok(())
}
