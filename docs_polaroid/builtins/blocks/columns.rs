//! The blocks of columns: rename, drop, drop_nulls and with_row_index.

use std::path::Path;

use polaroid_builtins::{Drop, DropNulls, Rename, WithRowIndex};
use polaroid_core::{Pointer, Stage};
use serde_json::{Value, json};

use crate::{Result, numbers, numbers_or_nulls, read_and_planned, registry, table};

/// Returns the faults of `block` with `args` over the columns `a` and `b`.
fn faults(
    block: &str,
    args: Value,
) -> Result<Vec<(Stage, Option<Pointer>, String)>> {
    crate::faults(json!({ "a": [1, 2], "b": [3, 4] }), block, args)
}

#[test]
fn rename_takes_a_mapping_of_old_names_to_new_and_swaps_two_at_once() -> Result {
    let rows = table(json!({ "a": [1], "b": [2], "c": [3] }))?;
    let swap = json!({ "mapping": { "a": "b", "b": "a" } });
    let swapped = read_and_planned::<Rename, 1>(swap, [&rows])?;
    assert_eq!(swapped.get_column_names(), ["b", "a", "c"]);
    assert_eq!(numbers(&swapped, "a")?, [2]);
    // Rust's two lists are not the args
    let lists = json!({ "existing": ["a"], "new": ["x"] });
    let refused = registry()
        .read("rename", &lists, Path::new(""))
        .err();
    assert_eq!(refused.map(|fault| fault.stage), Some(Stage::Args));
    Ok(())
}

#[test]
fn rename_and_drop_refuse_a_name_the_frame_lacks_at_the_check_unless_strict_is_off() -> Result {
    let why = "Polars cannot tell its columns: not found: \"zz\" not found".to_owned();
    let lacking = |at: Option<&str>| [(Stage::Columns, at.map(Pointer::from), why.clone())];
    assert_eq!(
        faults("rename", json!({ "mapping": { "zz": "c" } }))?,
        lacking(None)
    );
    assert_eq!(
        faults("drop", json!({ "columns": [{ "Column": "zz" }] }))?,
        lacking(Some("/columns/0"))
    );
    let lenient = json!({ "mapping": { "zz": "c" }, "strict": false });
    assert_eq!(faults("rename", lenient)?, []);
    let lenient = json!({ "columns": [{ "Column": "zz" }], "strict": false });
    assert_eq!(faults("drop", lenient)?, []);
    Ok(())
}

#[test]
fn a_rename_onto_a_name_the_frame_has_is_a_fault_at_stage_columns() -> Result {
    let why = |name: &str| {
        format!("Polars cannot tell its columns: duplicate: column '{name}' is duplicate")
    };
    let taken = json!({ "mapping": { "a": "b" } });
    assert_eq!(faults("rename", taken)?, [(Stage::Columns, None, why("b"))]);
    let one = json!({ "mapping": { "a": "c", "b": "c" } });
    assert_eq!(faults("rename", one)?, [(Stage::Columns, None, why("c"))]);
    Ok(())
}

#[test]
fn drop_removes_the_columns_and_takes_selectors_beside_them() -> Result {
    let rows = table(json!({ "a": [1], "tmp_x": [2], "tmp_y": [3], "b": [4] }))?;
    let temporary = json!({ "Selector": { "Matches": "^tmp_.*$" } });
    let args = json!({ "columns": [{ "Column": "a" }, temporary] });
    let dropped = read_and_planned::<Drop, 1>(args, [&rows])?;
    assert_eq!(dropped.get_column_names(), ["b"]);
    // a selector that finds nothing drops nothing, with `strict` on or off
    let nothing = json!([{ "Selector": { "Matches": "^zzz$" } }]);
    for strict in [true, false] {
        let args = json!({ "columns": nothing, "strict": strict });
        let kept = read_and_planned::<Drop, 1>(args, [&rows])?;
        assert!(kept.equals(&rows));
    }
    Ok(())
}

#[test]
fn a_list_of_columns_refuses_an_expression_that_is_no_column_or_selector_at_its_place() -> Result {
    let two = json!({ "Literal": { "Dyn": { "Int": 2 } } });
    let args = json!({ "columns": [{ "Column": "a" }, two] });
    let why = "cannot turn `dyn int: 2` into selector".to_owned();
    assert_eq!(
        faults("drop", args)?,
        [(Stage::Plan, Some("/columns/1".into()), why)]
    );
    Ok(())
}

#[test]
fn drop_nulls_looks_in_every_column_with_no_subset_and_in_none_with_an_empty_or_unfound_one()
-> Result {
    let rows = table(json!({ "a": [1, null, 3], "b": [null, 2, 3] }))?;
    let every = read_and_planned::<DropNulls, 1>(json!({}), [&rows])?;
    assert_eq!(numbers(&every, "a")?, [3]);
    let a = json!({ "subset": [{ "Column": "a" }] });
    let a = read_and_planned::<DropNulls, 1>(a, [&rows])?;
    assert_eq!(numbers(&a, "a")?, [1, 3]);
    let nothing = json!({ "Selector": { "Matches": "^zzz$" } });
    for subset in [json!([]), json!([nothing])] {
        let none = read_and_planned::<DropNulls, 1>(json!({ "subset": subset }), [&rows])?;
        assert_eq!(numbers_or_nulls(&none, "a")?, [Some(1), None, Some(3)]);
    }
    Ok(())
}

#[test]
fn with_row_index_numbers_the_rows_in_a_first_column_named_index_from_zero() -> Result {
    let rows = table(json!({ "a": [5, 6] }))?;
    let numbered = read_and_planned::<WithRowIndex, 1>(json!({}), [&rows])?;
    assert_eq!(numbered.get_column_names(), ["index", "a"]);
    assert_eq!(numbers(&numbered, "index")?, [0, 1]);
    let args = json!({ "name": "row", "offset": 1 });
    let numbered = read_and_planned::<WithRowIndex, 1>(args, [&rows])?;
    assert_eq!(numbers(&numbered, "row")?, [1, 2]);
    let why = "Polars cannot tell its columns: duplicate: duplicate column name a".to_owned();
    assert_eq!(
        faults("with_row_index", json!({ "name": "a" }))?,
        [(Stage::Columns, None, why)]
    );
    Ok(())
}
