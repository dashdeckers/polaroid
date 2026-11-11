//! `zip_binary` inside a query: literals on either side, Arrays, and both engines.

use polaroid_utils::ZipBinary;
use polars::prelude::*;
use serde_json::json;

use super::zip;
use crate::{ENGINES, Result, array_dtype, collected, expr, kernel, lists, lists_of};

/// Returns the expression of `zip_binary` with `op` over `left` and `right`.
fn zip_binary(
    op: &str,
    left: Expr,
    right: Expr,
) -> Result<Expr> {
    Ok(expr(
        kernel::<ZipBinary>(json!({ "op": op }))?,
        &[left, right],
    ))
}

/// Returns a frame of the one column `column`.
fn frame(column: Series) -> Result<LazyFrame> {
    Ok(DataFrame::new_infer_height(vec![column.into_column()])?.lazy())
}

#[test]
fn a_literal_on_either_side_is_broadcast_over_the_rows_and_the_operands_keep_their_order() -> Result
{
    let rows = lists("a", &[&[1.0, 2.0], &[3.0, 4.0]]);
    let template = lit(lists("t", &[&[10.0, 20.0]])).first();
    let plan = frame(rows)?.select([
        zip_binary("add", col("a"), template.clone())?.alias("right"),
        zip_binary("sub", template, col("a"))?.alias("left"),
    ]);
    for engine in ENGINES {
        let right = lists_of(&plan, engine, "right")?;
        assert_eq!(
            right,
            [
                [Some(11.0), Some(22.0)],
                [Some(13.0), Some(24.0)]
            ]
        );
        let left = lists_of(&plan, engine, "left")?;
        assert_eq!(
            left,
            [
                [Some(9.0), Some(18.0)],
                [Some(7.0), Some(16.0)]
            ]
        );
    }
    Ok(())
}

#[test]
fn a_literal_too_long_for_a_row_is_refused_by_that_row_and_columns_of_two_lengths_by_their_lengths()
-> Result {
    let rows = lists("a", &[&[1.0, 2.0], &[3.0]]);
    let template = lists("t", &[&[1.0, 2.0]]);
    let refusal = zip("add", &rows, &template)
        .err()
        .map(|error| error.to_string());
    let why = "zip_binary: a row's left and right lists differ in length (1 vs 2)";
    assert_eq!(refusal.as_deref(), Some(why));
    let three = lists("b", &[&[1.0], &[2.0], &[3.0]]);
    let refusal = zip("add", &rows, &three)
        .err()
        .map(|error| error.to_string());
    let why = "zip_binary: all inputs must have length 3 or 1 (got 2)";
    assert_eq!(refusal.as_deref(), Some(why));
    Ok(())
}

#[test]
fn an_array_column_and_an_array_literal_give_an_array_in_both_engines() -> Result {
    let two = array_dtype(DataType::Float64, 2);
    let rows = lists("a", &[&[1.0, 2.0], &[3.0, 4.0]]).cast(&two)?;
    let template = lists("t", &[&[10.0, 20.0]]).cast(&two)?;
    let plan =
        frame(rows)?.select([zip_binary("add", col("a"), lit(template).first())?.alias("r")]);
    let planned = plan
        .clone()
        .collect_schema()?;
    assert_eq!(planned.get("r"), Some(&two));
    for engine in ENGINES {
        assert_eq!(collected(plan.clone(), engine)?.schema(), &planned);
        let sums = lists_of(&plan, engine, "r")?;
        assert_eq!(
            sums,
            [
                [Some(11.0), Some(22.0)],
                [Some(13.0), Some(24.0)]
            ]
        );
    }
    Ok(())
}

#[test]
fn a_query_of_many_rows_gives_the_same_rows_in_memory_and_streaming() -> Result {
    let rows = (0..2000)
        .map(|i| {
            [
                f64::from(i),
                f64::from(i) + 1.0,
            ]
        })
        .collect::<Vec<_>>();
    let rows = rows
        .iter()
        .map(|row| &row[..])
        .collect::<Vec<_>>();
    let signs = lit(lists("t", &[&[1.0, -1.0]])).first();
    for dtype in [
        DataType::List(Box::new(DataType::Float64)),
        array_dtype(DataType::Float64, 2),
    ] {
        let column = lists("a", &rows).cast(&dtype)?;
        let plan = frame(column)?.select([zip_binary("mul", col("a"), signs.clone())?.alias("r")]);
        let in_memory = collected(plan.clone(), Engine::InMemory)?;
        let streaming = collected(plan.clone(), Engine::Streaming)?;
        assert!(in_memory.equals_missing(&streaming));
        let last = lists_of(&plan, Engine::Streaming, "r")?;
        assert_eq!(last.get(1999), Some(&vec![Some(1999.0), Some(-2000.0)]));
    }
    Ok(())
}
