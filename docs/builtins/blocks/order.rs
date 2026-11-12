//! The blocks of order: sort, top_k and bottom_k, each by Polars' sort options.

use polaroid_builtins::{BottomK, Sort, TopK};
use polaroid_core::{Block, Refusal, Stage};
use polars::prelude::*;
use serde_json::json;

use crate::{Result, checked, input, node, numbers, read_and_planned, refused};

#[test]
fn sort_orders_by_the_first_key_then_the_next_and_puts_nulls_first_either_way() -> Result {
    // b tells the rows apart: 5 is the row whose a is null
    let rows = df!("a" => [Some(2i64), None, Some(1), Some(2)], "b" => [3i64, 5, 9, 1])?;
    let by = json!([{ "Column": "a" }, { "Column": "b" }]);
    let up = read_and_planned::<Sort, 1>(json!({ "by": by }), [&rows])?;
    assert_eq!(numbers(&up, "b")?, [5, 9, 1, 3]);
    let down = json!({ "by": by, "options": { "descending": [true] } });
    let down = read_and_planned::<Sort, 1>(down, [&rows])?;
    assert_eq!(numbers(&down, "b")?, [5, 3, 1, 9]);
    Ok(())
}

#[test]
fn sort_takes_an_order_and_a_place_for_nulls_for_each_key() -> Result {
    let rows = df!(
        "a" => [Some(1i64), Some(1), None, Some(2)],
        "b" => [Some(1i64), None, Some(3), Some(4)],
        "row" => [1i64, 2, 3, 4]
    )?;
    let by = json!([{ "Column": "a" }, { "Column": "b" }]);
    let options = json!({ "descending": [false, true], "nulls_last": [true, false] });
    let sorted = read_and_planned::<Sort, 1>(json!({ "by": by, "options": options }), [&rows])?;
    // a up with nulls last, then b down with nulls first
    assert_eq!(numbers(&sorted, "row")?, [2, 1, 4, 3]);
    Ok(())
}

#[test]
fn maintain_order_of_a_sort_reaches_the_plan() -> Result {
    let rows = df!("a" => [1i64, 1])?;
    let args = json!({ "by": [{ "Column": "a" }], "options": { "maintain_order": true } });
    let sort: Sort = serde_json::from_value(args)?;
    let [plan] = sort
        .plan([input(&rows)])
        .map_err(|refusal| refusal.why)?;
    let DslPlan::Sort { sort_options, .. } = &plan.logical_plan else {
        return Err("no sort".into());
    };
    assert!(sort_options.maintain_order);
    Ok(())
}

#[test]
fn a_sort_with_no_keys_hands_the_frame_on_unchanged() -> Result {
    let rows = df!("a" => [3i64, 1, 2])?;
    let sorted = read_and_planned::<Sort, 1>(json!({ "by": [] }), [&rows])?;
    assert!(sorted.equals(&rows));
    Ok(())
}

#[test]
fn an_order_of_another_length_than_by_is_a_fault_at_stage_columns() -> Result {
    let by = json!([{ "Column": "a" }]);
    let pipeline = checked(json!([
        node(
            "rows",
            "rows",
            json!([]),
            json!({ "columns": { "a": [1, 2] } })
        ),
        node(
            "sorted",
            "sort",
            json!(["rows/frame"]),
            json!({ "by": by, "options": { "descending": [true, false] } })
        ),
    ]))?;
    let faults: Vec<_> = pipeline
        .faults()
        .map(|fault| (fault.node.clone(), fault.stage))
        .collect();
    assert_eq!(faults, [(Some("sorted".into()), Stage::Columns)]);
    Ok(())
}

#[test]
fn one_selector_in_by_refuses_an_order_for_each_of_its_columns_at_the_list_too_long() -> Result {
    let both = json!({ "Selector": { "ByName": { "names": ["a", "b"], "strict": true } } });
    let why = "one selector takes one order for its columns: write them one by one to order each";
    let args = json!({ "by": [both], "options": { "descending": [false, true] } });
    let descending = Some(Refusal::at("/options/descending", why));
    assert_eq!(refused::<Sort>(args)?, descending);
    let args = json!({ "by": [both], "options": { "nulls_last": [false, true] } });
    let nulls_last = Some(Refusal::at("/options/nulls_last", why));
    assert_eq!(refused::<Sort>(args)?, nulls_last);
    // one order for all its columns is not refused
    let args = json!({ "by": [both], "options": { "descending": [true] } });
    assert_eq!(refused::<Sort>(args)?, None);
    Ok(())
}

#[test]
fn a_sort_whose_selectors_find_no_column_hands_the_frame_on_unchanged() -> Result {
    let rows = df!("a" => [3i64, 1, 2])?;
    let none = json!({ "Selector": { "Matches": "^zzz$" } });
    let sorted = read_and_planned::<Sort, 1>(json!({ "by": [none] }), [&rows])?;
    assert!(sorted.equals(&rows));
    Ok(())
}

#[test]
fn top_k_and_bottom_k_refuse_selectors_that_find_no_column_at_the_check() -> Result {
    let none = json!({ "Selector": { "Matches": "^zzz$" } });
    for block in ["top_k", "bottom_k"] {
        let pipeline = checked(json!([
            node(
                "rows",
                "rows",
                json!([]),
                json!({ "columns": { "a": [3, 1, 2, 5, 4] } })
            ),
            node(
                "kept",
                block,
                json!(["rows/frame"]),
                json!({ "k": 2, "by": [none] })
            ),
        ]))?;
        let faults: Vec<_> = pipeline
            .faults()
            .map(|fault| (fault.stage, fault.at.clone(), fault.why.clone()))
            .collect();
        let why = r#"no column is found by cs.matches("^zzz$")"#.to_owned();
        assert_eq!(faults, [(Stage::Plan, Some("/by".into()), why)]);
    }
    Ok(())
}

#[test]
fn sort_top_k_and_bottom_k_refuse_a_limit() -> Result {
    let by = json!([{ "Column": "a" }]);
    let options = json!({ "limit": 1 });
    let why = "the options take no `limit`: Polars may or may not cut the rows to it";
    let limit = Some(Refusal::at("/options/limit", why));
    assert_eq!(
        refused::<Sort>(json!({ "by": by, "options": options }))?,
        limit
    );
    let ranked = json!({ "k": 1, "by": by, "options": options });
    assert_eq!(refused::<TopK>(ranked.clone())?, limit);
    assert_eq!(refused::<BottomK>(ranked)?, limit);
    Ok(())
}

#[test]
fn top_k_and_bottom_k_keep_the_rows_at_either_end_in_order() -> Result {
    let rows = df!("a" => [Some(2i64), None, Some(3), Some(1)])?;
    let args = json!({ "k": 2, "by": [{ "Column": "a" }] });
    let top = read_and_planned::<TopK, 1>(args.clone(), [&rows])?;
    assert_eq!(numbers(&top, "a")?, [3, 2]);
    let bottom = read_and_planned::<BottomK, 1>(args, [&rows])?;
    assert_eq!(numbers(&bottom, "a")?, [1, 2]);
    Ok(())
}

#[test]
fn top_k_and_bottom_k_put_nulls_last_whatever_nulls_last_says() -> Result {
    // b is ten times a, and 0 where a is null
    let rows = df!("a" => [Some(2i64), None, Some(3), Some(1)], "b" => [20i64, 0, 30, 10])?;
    for nulls_last in [false, true] {
        let options = json!({ "nulls_last": [nulls_last] });
        let args = json!({ "k": 4, "by": [{ "Column": "a" }], "options": options });
        let top = read_and_planned::<TopK, 1>(args.clone(), [&rows])?;
        assert_eq!(numbers(&top, "b")?, [30, 20, 10, 0]);
        let bottom = read_and_planned::<BottomK, 1>(args, [&rows])?;
        assert_eq!(numbers(&bottom, "b")?, [10, 20, 30, 0]);
    }
    Ok(())
}

#[test]
fn descending_turns_a_key_of_top_k_around_so_that_its_smallest_come_first() -> Result {
    let rows = df!("car" => [1i64, 2, 2, 3, 3], "t" => [5i64, 1, 2, 4, 3])?;
    let by = json!([{ "Column": "car" }, { "Column": "t" }]);
    let args = json!({ "k": 3, "by": by, "options": { "descending": [false, true] } });
    let top = read_and_planned::<TopK, 1>(args, [&rows])?;
    assert_eq!(numbers(&top, "car")?, [3, 3, 2]);
    assert_eq!(numbers(&top, "t")?, [3, 4, 1]);
    Ok(())
}

#[test]
fn top_k_and_bottom_k_refuse_no_keys() -> Result {
    let args = json!({ "k": 2, "by": [] });
    let why = "at least one key is needed: with none, the first `k` rows are kept, as `limit` does";
    let none = Some(Refusal::at("/by", why));
    assert_eq!(refused::<TopK>(args.clone())?, none);
    assert_eq!(refused::<BottomK>(args)?, none);
    Ok(())
}
