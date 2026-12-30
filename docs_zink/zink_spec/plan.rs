//! The column `plot` of a plan: a picture of each row, a PNG or an SVG, and none without it.

use polars::prelude::LazyFrame;
use serde_json::{Value, json};

use super::{Result, column, input, plan, plot, rows, with};

/// Returns a line of `x` over `y`, a figure for each row, in `format`.
fn line(format: &str) -> Value {
    json!({
        "figures": "row",
        "layers": [{ "mark": "line", "x": column("x"), "y": column("y") }],
        "width": 300, "height": 200, "format": format,
    })
}

/// Returns two rows of lists; the second has a `y` shorter than its `x`.
fn uneven() -> Value {
    json!([
        { "x": [0.0, 1.0], "y": [1.0, 2.0] },
        { "x": [0.0, 1.0, 2.0], "y": [1.0] },
    ])
}

#[test]
fn a_row_that_cannot_be_drawn_fails_the_collect_with_its_row_and_its_channel() -> Result {
    let failed = rows(uneven(), line("png"), true)
        .err()
        .ok_or("the rows were drawn")?
        .to_string();
    let why = "row 1, `/layers/0/y`: this has lists of other lengths than `/layers/0/x`";
    assert!(failed.contains(why), "{failed}");
    Ok(())
}

#[test]
fn a_frame_of_no_rows_gives_no_figure_with_keys_or_without() -> Result {
    let (frame, input) = input(&json!([{ "case": "a", "x": 0.0, "y": 1.0 }]))?;
    for by in [
        json!([]),
        json!([column("case")]),
    ] {
        let args = with(line("svg"), json!({ "figures": { "by": by } }));
        let height = |frame: LazyFrame| -> Result<usize> {
            Ok(plan(&plot(args.clone())?, frame, &input)?
                .collect()?
                .height())
        };
        assert_eq!(height(frame.clone())?, 1);
        assert_eq!(
            height(
                frame
                    .clone()
                    .limit(0)
            )?,
            0
        );
    }
    Ok(())
}

#[test]
fn a_png_has_two_pixels_to_each_of_the_figure() -> Result {
    let rows = json!([{ "x": [0.0, 1.0], "y": [1.0, 2.0] }]);
    let pictures = rows_of(rows, line("png"))?;
    let png = pictures
        .first()
        .ok_or("no picture")?;
    assert!(png.starts_with(b"\x89PNG"));
    let side = |at: usize| {
        png.get(at..at + 4)
            .and_then(|bytes| <[u8; 4]>::try_from(bytes).ok())
            .map(u32::from_be_bytes)
    };
    assert_eq!((side(16), side(20)), (Some(600), Some(400)));
    Ok(())
}

#[test]
fn an_svg_is_its_text_as_bytes() -> Result {
    let rows = json!([{ "x": [0.0, 1.0], "y": [1.0, 2.0] }]);
    let pictures = rows_of(rows, line("svg"))?;
    let svg = String::from_utf8(
        pictures
            .first()
            .ok_or("no picture")?
            .clone(),
    )?;
    assert!(svg.starts_with("<svg"), "{svg}");
    Ok(())
}

#[test]
fn rows_without_their_pictures_draw_none() -> Result {
    let gathered = rows(uneven(), line("png"), false)?;
    assert_eq!(gathered.height(), 2);
    assert!(
        gathered
            .column("plot")
            .is_err()
    );
    Ok(())
}

/// Returns the bytes of each picture of the plot of `args` over `table`.
fn rows_of(
    table: Value,
    args: Value,
) -> Result<Vec<Vec<u8>>> {
    let drawn = rows(table, args, true)?;
    Ok(drawn
        .column("plot")?
        .binary()?
        .iter()
        .flatten()
        .map(<[u8]>::to_vec)
        .collect())
}
