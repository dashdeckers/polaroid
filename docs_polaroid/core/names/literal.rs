//! A value where an expression is taken: under `Literal`, it is the Polars literal it is.

use polaroid_core::{Fault, series};
use polars::prelude::{
    Column,
    DataFrame,
    DataType,
    Expr,
    Field,
    IntoLazy,
    NULL,
    NamedFrom,
    PolarsResult,
    Series,
};
use serde_json::{Value, json};

use super::{call, col, document, lit, node, resolved, shop, why};

/// Returns what `expr` resolves to among the shop's names, selected.
fn selected(expr: Value) -> Result<Value, Fault> {
    let out = node("select", json!({ "exprs": [expr] }), json!({}));
    resolved(&document(shop()), &out).map(|args| args["exprs"][0].clone())
}

/// Returns the literal that the value `plain` becomes, as JSON.
fn literal(plain: Value) -> Result<Value, Fault> {
    let mut shop = document(shop());
    shop.values
        .insert("plain".into(), plain);
    let out = node(
        "select",
        json!({ "exprs": [{ "Literal": { "$value": "plain" } }] }),
        json!({}),
    );
    resolved(&shop, &out).map(|args| args["exprs"][0].clone())
}

/// Returns the type and length of the column that the literal of `plain` makes.
fn column(plain: Value) -> Result<(DataType, usize), String> {
    let expr = literal(plain).map_err(|fault| fault.why)?;
    let expr: Expr = serde_json::from_value(expr).map_err(|e| e.to_string())?;
    let frame = DataFrame::empty()
        .lazy()
        .select([expr.alias("v")])
        .collect()
        .map_err(|e| e.to_string())?;
    let column: &Column = frame
        .column("v")
        .map_err(|e| e.to_string())?;
    Ok((
        column
            .dtype()
            .clone(),
        column.len(),
    ))
}

#[test]
fn a_part_of_a_value_is_a_literal_in_an_expression() {
    let bound =
        selected(json!({ "$expr": "is_cheap" })).map(|expr| expr["BinaryExpr"]["right"].clone());
    assert_eq!(bound, Ok(lit(10)));
    // a slash in a key is escaped in the pointer to it
    let slashed = json!({ "Literal": { "$value": "bands", "at": "/per~1kg" } });
    assert_eq!(selected(slashed), Ok(lit(100)));
    // a row of a list by its number, then a field of it
    let ladder = json!({ "Literal": { "$value": "ladder", "at": "/1/lo" } });
    assert_eq!(selected(ladder), Ok(lit(10)));
}

#[test]
fn a_plain_value_is_the_literal_of_its_kind() {
    assert_eq!(literal(json!(2)), Ok(lit(2i64)));
    assert_eq!(literal(json!(0.5)), Ok(lit(0.5)));
    assert_eq!(literal(json!("a")), Ok(lit("a")));
    assert_eq!(literal(json!(true)), Ok(lit(true)));
    assert_eq!(literal(json!(null)), Ok(lit(NULL)));
}

#[test]
fn a_list_of_one_kind_is_a_column_of_that_kind_and_its_whole_numbers_are_64_bits_wide() {
    assert_eq!(column(json!([1, 2])), Ok((DataType::Int64, 2)));
    // whole numbers among other numbers are floats like them
    assert_eq!(column(json!([1, 2.5])), Ok((DataType::Float64, 2)));
    let lists = DataType::List(Box::new(DataType::Int64));
    assert_eq!(column(json!([[1], [2, 3]])), Ok((lists, 2)));
}

#[test]
fn an_object_is_one_struct_with_its_fields_in_their_order() {
    let object = json!({ "z": 1, "a": { "y": 2.5, "b": true }, "m": ["p", "q"] });
    let inner = DataType::Struct(vec![
        Field::new("y".into(), DataType::Float64),
        Field::new("b".into(), DataType::Boolean),
    ]);
    let fields = vec![
        Field::new("z".into(), DataType::Int64),
        Field::new("a".into(), inner),
        Field::new("m".into(), DataType::List(Box::new(DataType::String))),
    ];
    assert_eq!(column(object), Ok((DataType::Struct(fields), 1)));
}

#[test]
fn a_mixed_list_or_an_expression_is_no_literal() {
    let literal_of = |name: &str| why(selected(json!({ "Literal": { "$value": name } })));
    assert_eq!(
        literal_of("mixed"),
        "`@mixed` is no list of one kind, which a literal takes"
    );
    assert_eq!(
        literal_of("column"),
        "`@column` is an expression, which is no literal"
    );
    // a named expression under a literal is refused too
    let named = why(selected(json!({ "Literal": { "$expr": "rate" } })));
    assert_eq!(
        named,
        "`@rate` is an expression, and a literal takes a value"
    );
}

#[test]
fn a_part_of_what_a_hole_is_given_is_a_literal_under_a_literal() {
    let kept = |band: Value| {
        let predicate = call("in_band", json!({ "x": col("price"), "band": band }));
        selected(predicate).map(|expr| expr["Function"]["input"].clone())
    };
    let bounds = |lo: i64, hi: i64| Ok(json!([col("price"), lit(lo), lit(hi)]));
    // a part of a value, a row of a list, and an object written where it is given
    assert_eq!(
        kept(json!({ "$value": "bands", "at": "/cheap" })),
        bounds(0, 10)
    );
    assert_eq!(
        kept(json!({ "$value": "ladder", "at": "/0" })),
        bounds(0, 10)
    );
    assert_eq!(kept(json!({ "lo": 10, "hi": 100 })), bounds(10, 100));
    // an expression is no literal, though a value in its place would be
    let band = json!({ "lo": col("price"), "hi": 1 });
    let why_of = why(kept(band));
    assert_eq!(why_of, "`$band.lo` is an expression, which is no literal");
}

#[test]
fn series_turns_a_list_of_json_values_into_a_column_by_the_same_rule() -> PolarsResult<()> {
    let limits = series(
        "limit".into(),
        &[
            json!(3),
            json!(4.5),
            json!(null),
        ],
    )?;
    let floats = Series::new("limit".into(), [Some(3.0), Some(4.5), None]);
    assert!(limits.equals_missing(&floats));
    assert!(series("mixed".into(), &[json!(1), json!("two")]).is_err());
    Ok(())
}

/// Returns the type of the column `series` makes of `items`, or its error as text.
fn typed(items: Value) -> std::result::Result<DataType, String> {
    let items = items
        .as_array()
        .cloned()
        .unwrap_or_default();
    series("v".into(), &items)
        .map(|column| {
            column
                .dtype()
                .clone()
        })
        .map_err(|e| e.to_string())
}

#[test]
fn series_refuses_a_list_whose_values_polars_would_cast_to_one_type() {
    for items in [
        json!([[1], [2.5]]),
        json!([[1], [true]]),
        json!([["x"], [1]]),
        json!([{ "a": 1 }, { "b": 2 }]),
        json!([{ "a": 1 }, { "a": 2.5 }]),
        json!([1, "x"]),
    ] {
        assert!(typed(items.clone()).is_err(), "{items}");
    }
    assert_eq!(
        typed(json!([[1], [2.5]])),
        Err(
            "the values are not of one type: `[1]` would be cast to list[f64]; write every \
             number of the nested lists as a float if one is, and every field in every object"
                .to_owned()
        )
    );
}

#[test]
fn series_reads_nulls_empty_lists_and_a_float_among_whole_numbers() {
    let list = |inner: DataType| DataType::List(Box::new(inner));
    let field = |inner: DataType| DataType::Struct(vec![Field::new("a".into(), inner)]);
    for (items, kind) in [
        (json!([1, 2.5]), DataType::Float64),
        (json!([[1, 2.5]]), list(DataType::Float64)),
        (json!([null, 1]), DataType::Int64),
        (json!([]), DataType::Null),
        (json!([[], [1]]), list(DataType::Int64)),
        (json!([[null], [1]]), list(DataType::Int64)),
        (json!([[[null]], [[1]]]), list(list(DataType::Int64))),
        (json!([{ "a": 1 }, { "a": null }]), field(DataType::Int64)),
        (
            json!([{ "a": [null] }, { "a": [1] }]),
            field(list(DataType::Int64)),
        ),
    ] {
        assert_eq!(typed(items.clone()), Ok(kind), "{items}");
    }
}

#[test]
fn a_whole_number_above_the_largest_int64_is_a_uint64_alone_and_in_a_list() {
    let largest = 18446744073709551615u64;
    assert_eq!(literal(json!(largest)), Ok(lit(largest)));
    assert_eq!(column(json!(largest)), Ok((DataType::UInt64, 1)));
    assert_eq!(column(json!([largest])), Ok((DataType::UInt64, 1)));
    assert_eq!(typed(json!([largest])), Ok(DataType::UInt64));
}

#[test]
fn a_whole_number_above_the_largest_int64_beside_a_smaller_one_is_refused() {
    // Polars would make both floats
    assert_eq!(
        typed(json!([1, 18446744073709551615u64])),
        Err(
            "the values are not of one type: `1` would be cast to f64; write every number of the \
             nested lists as a float if one is, and every field in every object"
                .to_owned()
        )
    );
}
