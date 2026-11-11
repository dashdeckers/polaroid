//! The kernel `zip_binary`: per row, an operator of Polars applied to each pair of elements.

mod dtypes;
mod queries;

use polaroid_utils::{Kernel, ZipBinary};
use polars::prelude::*;
use serde_json::json;

use crate::{Result, agree, floats, kernel, list_at, nullable, parsed, refusal};

/// The left elements of pairs that tell the operators apart: NaN, signed zeros, nulls, infinities.
const LEFT: &str = "1 2 nan nan -0  0 null    1 null inf -inf   5 1 0";

/// The right elements of the same pairs, with zeros to divide by.
const RIGHT: &str = "2 0   5 nan  0 -0    1 null null inf  inf nan 0 0";

/// Polars' own operator on two columns.
type Operator = fn(&Series, &Series) -> PolarsResult<Series>;

/// The operators on floats, each with Polars' own operator on two columns.
const FLOAT_OPS: [(&str, Operator); 10] = [
    ("add", |a, b| a + b),
    ("sub", |a, b| a - b),
    ("mul", |a, b| a * b),
    ("div", |a, b| a / b),
    ("gt", |a, b| {
        Ok(a.gt(b)?
            .into_series())
    }),
    ("ge", |a, b| {
        Ok(a.gt_eq(b)?
            .into_series())
    }),
    ("lt", |a, b| {
        Ok(a.lt(b)?
            .into_series())
    }),
    ("le", |a, b| {
        Ok(a.lt_eq(b)?
            .into_series())
    }),
    ("eq", |a, b| {
        Ok(a.equal(b)?
            .into_series())
    }),
    ("ne", |a, b| {
        Ok(a.not_equal(b)?
            .into_series())
    }),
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
fn every_float_operator_gives_per_element_what_polars_gives_and_the_pairs_tell_each_apart() -> Result
{
    let [a, b, left, right] = pairs(&DataType::Float64)?;
    let mut seen: Vec<Vec<Option<f64>>> = Vec::new();
    for (op, polars) in FLOAT_OPS {
        let expected = floats(&polars(&a, &b)?)?;
        let got = list_at(&zip(op, &left, &right)?, 0)?;
        assert!(agree(&got, &expected), "{op}: {got:?} against {expected:?}");
        assert!(
            !seen
                .iter()
                .any(|other| agree(other, &expected)),
            "{op}"
        );
        seen.push(expected);
    }
    Ok(())
}

#[test]
fn on_float32_values_every_operator_gives_what_polars_gives_in_float32() -> Result {
    let [a, b, left, right] = pairs(&DataType::Float32)?;
    for (op, polars) in FLOAT_OPS {
        let expected = polars(&a, &b)?;
        let got = zip(op, &left, &right)?;
        let inner = got
            .dtype()
            .inner_dtype()
            .cloned();
        assert_eq!(inner.as_ref(), Some(expected.dtype()), "{op}");
        assert!(agree(&list_at(&got, 0)?, &floats(&expected)?), "{op}");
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
