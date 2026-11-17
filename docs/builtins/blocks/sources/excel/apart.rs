//! Two `read_excel` nodes in one run stay apart, though Polars merges two maps of one name.

use std::sync::Arc;

use polaroid_core::FrameId;
use polaroid_run::collect;
use polars::prelude::*;
use serde_json::{Value, json};

use super::{book, texts};
use crate::core_tests::blocks::Scratch;
use crate::workbooks::workbook;
use crate::{Result, checked, node, numbers, streamed};

/// Returns the frames of the nodes of `a` and `b`, each alone, then both and their stack at once.
fn together(
    a: Value,
    b: Value,
) -> Result<Vec<DataFrame>> {
    let union = json!({ "options": { "diagonal": true, "to_supertypes": true } });
    let pipeline = checked(json!([
        node("a", "read_excel", json!([]), a),
        node("b", "read_excel", json!([]), b),
        node("both", "concat", json!(["a/frame", "b/frame"]), union),
    ]))?;
    let frame = |id: &str| FrameId::new(id.into(), "frame");
    let mut frames = collect(&pipeline, &[frame("a")])?;
    frames.extend(collect(&pipeline, &[frame("b")])?);
    frames.extend(collect(
        &pipeline,
        &[
            frame("a"),
            frame("b"),
            frame("both"),
        ],
    )?);
    Ok(frames)
}

/// Checks that the frames of `together` are the same alone and at once, and the stack of both.
fn kept_apart(frames: &[DataFrame]) -> Result {
    let [a, b, a_too, b_too, both] = frames else {
        return Err("not five frames".into());
    };
    assert!(!a.equals_missing(b));
    assert!(a.equals_missing(a_too) && b.equals_missing(b_too));
    let union = UnionArgs {
        diagonal: true,
        to_supertypes: true,
        ..UnionArgs::default()
    };
    let stacked = streamed(concat(
        [
            a.clone().lazy(),
            b.clone().lazy(),
        ],
        union,
    )?)?;
    assert!(both.equals_missing(&stacked));
    Ok(())
}

#[test]
fn two_maps_of_one_name_over_one_frame_merge_in_polars_and_a_read_excel_plans_its_own() -> Result {
    let shared = DataFrame::empty().lazy();
    let schema: Arc<dyn UdfSchema> = Arc::new(|_: &Schema| {
        Ok(Arc::new(Schema::from_iter([Field::new(
            "n".into(),
            DataType::Int64,
        )])))
    });
    let map = |n: i64| {
        let rows = move |_: DataFrame| df!("n" => [n]);
        shared.clone().map(
            rows,
            OptFlags::empty(),
            Some(schema.clone()),
            Some("read_excel"),
        )
    };
    let union = UnionArgs::default();
    let both = streamed(concat([map(1), map(2)], union)?)?;
    assert_eq!(numbers(&both, "n")?, [1, 1]);
    Ok(())
}

#[test]
fn two_nodes_on_two_sheets_of_one_workbook_keep_their_own_rows_in_one_run() -> Result {
    let scratch = Scratch::new();
    let sheets = [
        ("one", json!([["n"], ["a"]])),
        ("two", json!([["n"], ["b"]])),
    ];
    let path = book(&scratch, &sheets)?;
    let a = json!({ "path": path, "sheet_name": "one" });
    let b = json!({ "path": path, "sheet_name": "two" });
    let frames = together(a, b)?;
    kept_apart(&frames)?;
    let both = frames
        .last()
        .ok_or("no frame")?;
    assert_eq!(
        texts(both, "n")?,
        [
            Some("a".into()),
            Some("b".into())
        ]
    );
    Ok(())
}

#[test]
fn two_workbooks_two_header_rows_or_two_types_of_one_sheet_keep_their_own_rows() -> Result {
    let scratch = Scratch::new();
    let rows = json!([["n"], [1], [2]]);
    let one = book(&scratch, &[("cars", rows.clone())])?;
    let other = workbook(&scratch, "other.xlsx", &[("cars", json!([["n"], [3]]))])?;
    let other = other
        .display()
        .to_string();
    let int = json!({ "n": "Int64" });
    for (a, b) in [
        (json!({ "path": one }), json!({ "path": other })),
        (
            json!({ "path": one }),
            json!({ "path": one, "header_row": 1 }),
        ),
        (
            json!({ "path": one }),
            json!({ "path": one, "schema_overrides": int }),
        ),
    ] {
        kept_apart(&together(a, b)?)?;
    }
    Ok(())
}

#[test]
fn the_same_sheet_read_twice_is_the_same_frame() -> Result {
    let scratch = Scratch::new();
    let path = book(&scratch, &[("cars", json!([["n"], [1]]))])?;
    let frames = together(json!({ "path": path }), json!({ "path": path }))?;
    let [a, b, ..] = frames.as_slice() else {
        return Err("no frames".into());
    };
    assert!(a.equals_missing(b));
    Ok(())
}
