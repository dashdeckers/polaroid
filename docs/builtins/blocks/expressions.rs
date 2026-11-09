//! The expression blocks: with_columns, select, filter and group_by, each one call to Polars.

use polaroid_builtins::{Filter, GroupBy, Select, WithColumns};
use polars::prelude::*;
use serde_json::json;

use crate::{Result, numbers, planned};

#[test]
fn with_columns_adds_a_column_and_one_with_a_name_already_there_replaces_it() -> Result {
    let rows = df!("n" => [1i64, 2, 3])?;
    let twice = (col("n") * lit(2)).alias("twice");
    let block = WithColumns {
        exprs: vec![twice, col("n") + lit(10)],
    };
    let added = planned(&block, &rows)?;
    assert_eq!(added.get_column_names(), ["n", "twice"]);
    // each expression reads the frame as it came in
    assert_eq!(numbers(&added, "twice")?, [2, 4, 6]);
    assert_eq!(numbers(&added, "n")?, [11, 12, 13]);
    Ok(())
}

#[test]
fn select_keeps_only_the_columns_of_its_expressions_in_their_order() -> Result {
    let rows = df!("a" => [1i64, 2], "b" => [10i64, 20], "c" => [5i64, 6])?;
    let sum = (col("a") + col("b")).alias("sum");
    let block = Select {
        exprs: vec![col("c"), sum],
    };
    let selected = planned(&block, &rows)?;
    assert_eq!(selected.get_column_names(), ["c", "sum"]);
    assert_eq!(numbers(&selected, "sum")?, [11, 22]);
    Ok(())
}

#[test]
fn filter_keeps_the_rows_where_every_predicate_holds() -> Result {
    let rows = df!("a" => [1i64, 2, 3, 4])?;
    let block = Filter {
        predicates: vec![
            col("a").gt(lit(1)),
            col("a").lt(lit(4)),
        ],
    };
    assert_eq!(numbers(&planned(&block, &rows)?, "a")?, [2, 3]);
    Ok(())
}

#[test]
fn every_predicate_of_filter_sees_the_whole_frame_and_none_keeps_every_row() -> Result {
    let rows = df!("x" => [1i64, -1], "y" => [1i64, 5])?;
    // the largest y is 5, in the row that x > 0 drops
    let largest = col("y").eq(col("y").max());
    let block = Filter {
        predicates: vec![col("x").gt(lit(0)), largest],
    };
    assert_eq!(planned(&block, &rows)?.height(), 0);
    let none = Filter { predicates: vec![] };
    assert!(planned(&none, &rows)?.equals(&rows));
    Ok(())
}

#[test]
fn group_by_makes_one_row_per_group_in_the_order_they_first_appear_when_asked() -> Result {
    let rows = df!("k" => ["b", "a", "b"], "n" => [1i64, 2, 3])?;
    let block = GroupBy {
        by: vec![col("k")],
        aggs: vec![col("n").sum()],
        maintain_order: true,
    };
    let grouped = planned(&block, &rows)?;
    assert_eq!(grouped.get_column_names(), ["k", "n"]);
    assert_eq!(numbers(&grouped, "n")?, [4, 2]);
    Ok(())
}

#[test]
fn group_by_with_no_keys_makes_all_rows_one_group() -> Result {
    let rows = df!("n" => [1i64, 2, 3])?;
    let block = GroupBy {
        by: vec![],
        aggs: vec![col("n").sum()],
        maintain_order: false,
    };
    assert_eq!(numbers(&planned(&block, &rows)?, "n")?, [6]);
    Ok(())
}

#[test]
fn maintain_order_of_group_by_may_be_left_out_and_is_then_off() -> Result {
    let block: GroupBy = serde_json::from_value(json!({ "by": [], "aggs": [] }))?;
    assert!(!block.maintain_order);
    Ok(())
}
