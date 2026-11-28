//! The blocks of shapes: unnest of structs, explode of lists, and unpivot of columns into rows.

use polaroid_builtins::{Explode, Unnest, Unpivot};
use polaroid_core::{Refusal, Stage};
use serde_json::{Value, json};

use crate::{
    Result,
    faults,
    numbers,
    numbers_or_nulls,
    over,
    read_and_planned,
    refused,
    run,
    stopped,
    table,
    texts,
};

/// Returns a selector that finds no column.
fn nothing() -> Value {
    json!({ "Selector": { "Matches": "^zzz$" } })
}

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
    let names = [
        "id", "point.x", "point.y", "size",
    ];
    assert_eq!(point.get_column_names(), names);
    // an empty list, or selectors that find nothing, unnest no column
    for columns in [json!([]), json!([nothing()])] {
        let none = read_and_planned::<Unnest, 1>(json!({ "columns": columns }), [&rows])?;
        assert!(none.equals(&rows));
    }
    Ok(())
}

#[test]
fn an_unnested_field_named_like_a_column_or_field_checks_as_one_and_fails_at_the_run() -> Result {
    let why = "duplicate: could not create a new DataFrame: column with name 'x' has more than \
               one occurrence";
    let structs = json!({ "a": [{ "x": 1 }], "b": [{ "x": 2 }] });
    let (columns, rows) = run(over(structs, "unnest", json!({})))?;
    assert_eq!(columns, ["x"]);
    assert_eq!(stopped(rows).as_deref(), Some(why));
    let column = json!({ "x": [1], "a": [{ "x": 1 }] });
    let (columns, rows) = run(over(column, "unnest", json!({})))?;
    assert_eq!(columns, ["x"]);
    assert_eq!(stopped(rows).as_deref(), Some(why));
    Ok(())
}

#[test]
fn explode_makes_a_row_of_each_element_and_a_null_row_of_a_null_or_an_empty_list() -> Result {
    let args = json!({ "columns": [{ "Column": "l" }] });
    assert_eq!(exploded(args)?, [Some(1), Some(2), None, None]);
    // two columns explode together, and lists of unequal lengths in one row fail at the run
    let pairs = json!({ "l": [[1, 2]], "m": [[3]] });
    let both = json!({ "columns": [{ "Column": "l" }, { "Column": "m" }] });
    let why = "lengths don't match: exploded columns must have matching element counts";
    assert_eq!(
        stopped(run(over(pairs, "explode", both))?.1).as_deref(),
        Some(why)
    );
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
fn explode_with_no_columns_or_selectors_that_find_none_is_a_fault_of_polars_at_stage_columns()
-> Result {
    let why = "Polars cannot tell its columns: no columns provided in explode".to_owned();
    for columns in [json!([]), json!([nothing()])] {
        let found = faults(
            json!({ "l": [[1]] }),
            "explode",
            json!({ "columns": columns }),
        )?;
        assert_eq!(found, [(Stage::Columns, None, why.clone())]);
    }
    Ok(())
}

#[test]
fn explode_of_a_column_that_is_no_list_checks_with_the_columns_unchanged_and_fails_at_the_run()
-> Result {
    let rows = json!({ "id": [1, 2], "l": [[1], [2]] });
    let id = json!({ "columns": [{ "Column": "id" }] });
    let (columns, rows) = run(over(rows, "explode", id))?;
    assert_eq!(columns, ["id", "l"]);
    let why = "`explode` operation not supported for dtype `i64`";
    assert_eq!(stopped(rows).as_deref(), Some(why));
    Ok(())
}

#[test]
fn unpivot_with_no_on_stacks_every_column_not_in_index_and_values_of_two_types_as_texts() -> Result
{
    let rows = table(json!({ "id": [1], "a": [2], "s": ["x"] }))?;
    let id = json!([{ "Column": "id" }]);
    let long = read_and_planned::<Unpivot, 1>(json!({ "index": id }), [&rows])?;
    assert_eq!(long.get_column_names(), ["id", "variable", "value"]);
    assert_eq!(texts(&long, "variable")?, ["a", "s"]);
    assert_eq!(texts(&long, "value")?, ["2", "x"]);
    // an empty `on`, or selectors that find nothing, stack none
    for on in [json!([]), json!([nothing()])] {
        let none = read_and_planned::<Unpivot, 1>(json!({ "on": on, "index": id }), [&rows])?;
        assert_eq!(none.height(), 0);
    }
    // with no index, only the names and the values are left
    let bare = read_and_planned::<Unpivot, 1>(json!({ "on": [{ "Column": "a" }] }), [&rows])?;
    assert_eq!(bare.get_column_names(), ["variable", "value"]);
    Ok(())
}

#[test]
fn unpivot_stacks_each_row_in_turn_the_columns_of_on_as_given_or_in_the_frames_order() -> Result {
    let rows = table(json!({ "id": [1, 2], "a": [10, 20], "b": [11, 21], "c": [12, 22] }))?;
    let stacked = |on: Value| -> Result<(Vec<i64>, Vec<String>)> {
        let args = json!({ "on": on, "index": [{ "Column": "id" }] });
        let long = read_and_planned::<Unpivot, 1>(args, [&rows])?;
        Ok((numbers(&long, "id")?, texts(&long, "variable")?))
    };
    // streamed, row by row; Python's engine in memory stacks each column of `on` whole instead
    let cb = json!([{ "Column": "c" }, { "Column": "b" }]);
    assert_eq!(
        stacked(cb)?,
        (
            vec![1, 1, 2, 2],
            vec![
                "c".into(),
                "b".into(),
                "c".into(),
                "b".into()
            ]
        )
    );
    // as in Python, the names and the selector are joined into one selector of the frame's order
    let a = json!({ "Selector": { "Matches": "^a$" } });
    let cab = json!([{ "Column": "c" }, a, { "Column": "b" }]);
    let (_, names) = stacked(cab)?;
    assert_eq!(names, ["a", "b", "c", "a", "b", "c"]);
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
fn unpivot_names_that_an_index_column_has_are_a_fault_of_polars_at_stage_columns() -> Result {
    let rows = json!({ "id": [1], "a": [2] });
    let why = "Polars cannot tell its columns: duplicate: duplicate column name 'id'".to_owned();
    for name in ["variable_name", "value_name"] {
        let mut args = json!({ "index": [{ "Column": "id" }] });
        args[name] = json!("id");
        let found = faults(rows.clone(), "unpivot", args)?;
        assert_eq!(found, [(Stage::Columns, None, why.clone())]);
    }
    Ok(())
}

#[test]
fn unpivot_of_columns_with_no_common_type_is_a_panic_of_polars_caught_at_the_check() -> Result {
    let rows = json!({ "n": [1], "l": [[1]] });
    let both = json!({ "on": [{ "Column": "n" }, { "Column": "l" }] });
    let why = "called `Result::unwrap()` on an `Err` value: SchemaMismatch(ErrString(\"failed to \
               determine supertype of i64 and list[i64]\"))";
    assert_eq!(
        faults(rows, "unpivot", both)?,
        [(Stage::Panic, None, why.to_owned())]
    );
    Ok(())
}
