//! The picture of one row, as a program that shows a plot draws it: the bytes `plan` gives it.

use polars::prelude::{DataFrame, Schema};
use serde_json::{Value, json};
use zink_spec::{Plot, picture};

use super::{Result, column, input, rows};

/// Returns the input columns, the rows less `plot`, and the pictures.
fn drawn(
    table: Value,
    args: &Value,
) -> Result<(Schema, DataFrame, Vec<Vec<u8>>)> {
    let input = (*input(&table)?.1).clone();
    let gathered = rows(table.clone(), args.clone(), false)?;
    let pictures = rows(table, args.clone(), true)?
        .column("plot")?
        .binary()?
        .iter()
        .map(|bytes| {
            bytes
                .map(<[u8]>::to_vec)
                .ok_or("a row without a picture")
        })
        .collect::<std::result::Result<_, _>>()?;
    Ok((input, gathered, pictures))
}

/// Returns the picture of `row`, its refusal as an error.
fn one(
    plot: &Plot,
    input: &Schema,
    rows: &DataFrame,
    row: usize,
) -> Result<Vec<u8>> {
    picture(plot, input, rows, row).map_err(|refusal| refusal.why.into())
}

/// Returns three figures of dots by `kind`, the last drawing only `b`, in `format`.
fn kinds(format: &str) -> (Value, Value) {
    let table = json!([
        { "figure": "one", "kind": "a", "x": 0.0, "y": 1.0 },
        { "figure": "one", "kind": "b", "x": 1.0, "y": 2.0 },
        { "figure": "two", "kind": "c", "x": 0.0, "y": 2.0 },
        { "figure": "three", "kind": "b", "x": 0.0, "y": 3.0 },
    ]);
    let args = json!({
        "figures": { "by": [column("figure")] },
        "layers": [{ "mark": "dots", "x": column("x"), "y": column("y"), "hue": column("kind") }],
        "legend": "right", "width": 300, "height": 200, "format": format,
    });
    (table, args)
}

/// Returns two rows of lists; the second has a `y` shorter than its `x`.
fn uneven() -> (Value, Value) {
    let table = json!([
        { "x": [0.0, 1.0], "y": [1.0, 2.0] },
        { "x": [0.0, 1.0, 2.0], "y": [1.0] },
    ]);
    let args = json!({
        "figures": "row",
        "layers": [{ "mark": "line", "x": column("x"), "y": column("y") }],
        "width": 300, "height": 200, "format": "png",
    });
    (table, args)
}

#[test]
fn the_picture_of_a_row_is_the_bytes_the_plan_puts_in_its_column() -> Result {
    for format in ["svg", "png"] {
        let (table, args) = kinds(format);
        let (input, gathered, pictures) = drawn(table, &args)?;
        let plot: Plot = serde_json::from_value(args)?;
        assert_eq!(pictures.len(), 3);
        for (row, written) in pictures
            .iter()
            .enumerate()
        {
            assert!(
                one(&plot, &input, &gathered, row)? == *written,
                "{format}, row {row}"
            );
        }
    }
    Ok(())
}

#[test]
fn the_picture_of_one_row_keeps_the_colours_and_panels_of_the_whole_frame() -> Result {
    let (table, args) = kinds("svg");
    let (input, gathered, _) = drawn(table, &args)?;
    let plot: Plot = serde_json::from_value(args)?;
    let three = String::from_utf8(one(&plot, &input, &gathered, 2)?)?;
    assert!(three.contains("#ff7f0e") && !three.contains("#1f77b4"));
    let alone = String::from_utf8(one(&plot, &input, &gathered.slice(2, 1), 0)?)?;
    assert!(alone.contains("#1f77b4"));
    Ok(())
}

#[test]
fn a_row_that_cannot_be_drawn_is_refused_at_its_channel_and_the_others_draw() -> Result {
    let (table, args) = uneven();
    let (input, gathered) = (
        (*input(&table)?.1).clone(),
        rows(table, args.clone(), false)?,
    );
    let plot: Plot = serde_json::from_value(args)?;
    assert!(one(&plot, &input, &gathered, 0)?.starts_with(b"\x89PNG"));
    let refused = picture(&plot, &input, &gathered, 1)
        .err()
        .ok_or("row 1 was drawn")?;
    assert_eq!(refused.at, Some("/layers/0/y".to_owned()));
    assert!(picture(&plot, &input, &gathered, 2).is_err());
    Ok(())
}
