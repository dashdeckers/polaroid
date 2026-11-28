//! The kernel `zip_binary`: per row, an operator of Polars applied to each pair of elements.

mod dtypes;
mod queries;

use polaroid_plugin::Kernel;
use polaroid_utils::ZipBinary;
use polars::prelude::*;
use serde_json::json;

use crate::columns::{lists, nullable, parsed};
use crate::results::{agree, floats, list_at};
use crate::{Result, kernel, refusal};

/// The left elements of pairs that tell the operators apart: NaN, signed zeros, nulls, infinities.
const LEFT: &str = "1 2 nan nan -0  0 null    1 null inf -inf   5 1 0";

/// The right elements of the same pairs, with zeros to divide by.
const RIGHT: &str = "2 0   5 nan  0 -0    1 null null inf  inf nan 0 0";

/// The rows of each float operator for `LEFT` and `RIGHT` by 2.0.0's rule, written out by hand.
const ROWS: [&str; 10] = [
    "add   3   2 nan nan   0   0 null null null inf  nan nan   1   0",
    "sub  -1   2 nan nan  -0   0 null null null nan -inf nan   1   0",
    "mul   2   0 nan nan  -0  -0 null null null inf -inf nan   0   0",
    "div 0.5 inf nan nan nan nan null null null nan  nan nan inf nan",
    "gt    0   1   1   0   0   0 null null null   0    0   0   1   0",
    "ge    0   1   1   1   1   1 null null null   1    0   0   1   1",
    "lt    1   0   0   0   0   0 null null null   0    1   1   0   0",
    "le    1   0   0   1   1   1 null null null   1    1   1   0   1",
    "eq    0   0   0   1   1   1 null null null   1    0   0   0   1",
    "ne    1   1   1   0   0   0 null null null   0    1   1   1   0",
];

/// Polars' own operator on two columns.
type Operator = fn(&Series, &Series) -> PolarsResult<Series>;

/// Polars' own float operators, in the order of `ROWS`.
const POLARS: [Operator; 10] = [
    |a, b| a + b,
    |a, b| a - b,
    |a, b| a * b,
    |a, b| a / b,
    |a, b| Ok(Series::from(a.gt(b)?)),
    |a, b| Ok(Series::from(a.gt_eq(b)?)),
    |a, b| Ok(Series::from(a.lt(b)?)),
    |a, b| Ok(Series::from(a.lt_eq(b)?)),
    |a, b| Ok(Series::from(a.equal(b)?)),
    |a, b| Ok(Series::from(a.not_equal(b)?)),
];

/// Returns the column `zip_binary` with `op` makes of the columns `left` and `right`.
fn zip(
    op: &str,
    left: &Series,
    right: &Series,
) -> Result<Series> {
    let kernel = kernel::<ZipBinary>(json!({ "op": op }))?;
    Ok(kernel.call(&[left.clone(), right.clone()])?)
}

/// Returns the pairs of `LEFT` and `RIGHT` as two columns and as one row of each, cast to `inner`.
fn pairs(inner: &DataType) -> Result<[Series; 4]> {
    let (left, right) = (parsed(LEFT)?, parsed(RIGHT)?);
    Ok([
        Series::new("a".into(), &left).cast(inner)?,
        Series::new("b".into(), &right).cast(inner)?,
        nullable("a", &[Some(&left)]).cast(&DataType::List(Box::new(inner.clone())))?,
        nullable("b", &[Some(&right)]).cast(&DataType::List(Box::new(inner.clone())))?,
    ])
}

#[test]
fn each_float_operator_gives_the_rows_of_2_0_0_and_of_polars_in_either_float_dtype() -> Result {
    for inner in [
        DataType::Float64,
        DataType::Float32,
    ] {
        let [a, b, left, right] = pairs(&inner)?;
        for (row, polars) in ROWS
            .into_iter()
            .zip(POLARS)
        {
            let (op, rows) = row
                .split_once(' ')
                .ok_or("a row has no operator")?;
            let (got, expected) = (zip(op, &left, &right)?, polars(&a, &b)?);
            assert_eq!(
                got.dtype()
                    .inner_dtype(),
                Some(expected.dtype()),
                "{op}"
            );
            let got = list_at(&got, 0)?;
            assert!(agree(&got, &parsed(rows)?), "{op} {inner}: {got:?}");
            assert!(agree(&got, &floats(&expected)?), "{op} {inner}");
        }
    }
    Ok(())
}

#[test]
fn and_and_or_follow_kleene_logic_as_polars_does() -> Result {
    let tri = [Some(true), Some(false), None];
    let a = tri
        .iter()
        .flat_map(|&x| [x; 3])
        .collect::<Vec<_>>();
    let b = [tri; 3].concat();
    let (left, right) = (nullable("a", &[Some(&a)]), nullable("b", &[Some(&b)]));
    let (a, b) = (
        BooleanChunked::new("a".into(), &a),
        BooleanChunked::new("b".into(), &b),
    );
    let and = list_at(&zip("and", &left, &right)?, 0)?;
    assert_eq!(and, floats(&(&a & &b).into_series())?);
    assert_eq!(and, parsed("1 0 null 0 0 0 null 0 null")?);
    let or = list_at(&zip("or", &left, &right)?, 0)?;
    assert_eq!(or, floats(&(&a | &b).into_series())?);
    assert_eq!(or, parsed("1 1 1 1 0 null 1 null null")?);
    Ok(())
}

#[test]
fn a_null_row_on_either_side_gives_a_null_row_for_every_operator() -> Result {
    let floats = [
        nullable("a", &[Some(&[Some(1.0)]), None]),
        nullable("b", &[None, Some(&[Some(1.0)])]),
    ];
    let flags = [
        nullable("a", &[Some(&[Some(true)]), None]),
        nullable("b", &[None, Some(&[Some(true)])]),
    ];
    for op in [
        "add", "sub", "mul", "div", "and", "or", "gt", "ge", "lt", "le", "eq", "ne",
    ] {
        let [left, right] = if ["and", "or"].contains(&op) {
            &flags
        } else {
            &floats
        };
        let nulls = zip(op, left, right)?.is_null();
        assert_eq!(
            nulls
                .iter()
                .collect::<Vec<_>>(),
            [Some(true); 2],
            "{op}"
        );
    }
    Ok(())
}

#[test]
fn empty_lists_zip_to_an_empty_list_for_every_operator() -> Result {
    let floats = nullable::<f64>("a", &[Some(&[])]);
    let flags = nullable::<bool>("a", &[Some(&[])]);
    for op in [
        "add", "sub", "mul", "div", "and", "or", "gt", "ge", "lt", "le", "eq", "ne",
    ] {
        let empty = if ["and", "or"].contains(&op) {
            &flags
        } else {
            &floats
        };
        assert_eq!(list_at(&zip(op, empty, empty)?, 0)?, [], "{op}");
    }
    Ok(())
}

#[test]
fn lists_of_two_lengths_are_refused_with_both_lengths_and_no_row() -> Result {
    let left = nullable(
        "a",
        &[
            Some(&[Some(1.0), Some(2.0)]),
            Some(&[Some(3.0)]),
        ],
    );
    let right = nullable("b", &[Some(&[Some(1.0), Some(2.0)][..]); 2]);
    let why = "zip_binary: a row's left and right lists differ in length (1 vs 2)";
    let add = kernel::<ZipBinary>(json!({ "op": "add" }))?;
    assert_eq!(refusal(add.call(&[left, right])), Some(why.to_string()));
    Ok(())
}

#[test]
fn columns_of_two_lengths_are_refused_with_both_lengths() -> Result {
    let two = lists("a", &[&[1.0], &[2.0]]);
    let three = lists("b", &[&[1.0], &[2.0], &[3.0]]);
    let add = kernel::<ZipBinary>(json!({ "op": "add" }))?;
    let why = "zip_binary: all inputs must have length 3 or 1 (got 2)";
    assert_eq!(refusal(add.call(&[two, three])).as_deref(), Some(why));
    Ok(())
}
