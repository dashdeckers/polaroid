//! The stacking blocks: concat by Polars' `UnionArgs`, and concat_horizontal.

use std::path::Path;

use polaroid_builtins::{Concat, ConcatHorizontal};
use polars::prelude::*;
use serde_json::json;

use crate::{Result, read_and_planned, registry};

#[test]
fn concat_matches_the_columns_by_name_when_diagonal_and_casts_them_when_to_supertypes() -> Result {
    let top = df!("a" => [1i64], "b" => ["x"])?;
    let bottom = df!("a" => [2i64], "c" => [true])?;
    assert!(read_and_planned::<Concat, 2>(json!({}), [&top, &bottom]).is_err());
    let diagonal = json!({ "options": { "diagonal": true } });
    let all = read_and_planned::<Concat, 2>(diagonal, [&top, &bottom])?;
    assert_eq!(all.get_column_names(), ["a", "b", "c"]);
    assert_eq!(
        all.column("c")?
            .null_count(),
        1
    );
    let whole = df!("a" => [1i64])?;
    let float = df!("a" => [2.5])?;
    assert!(read_and_planned::<Concat, 2>(json!({}), [&whole, &float]).is_err());
    let relaxed = json!({ "options": { "to_supertypes": true } });
    let relaxed = read_and_planned::<Concat, 2>(relaxed, [&whole, &float])?;
    assert_eq!(
        relaxed
            .column("a")?
            .dtype(),
        &DataType::Float64
    );
    let both = json!({ "options": { "diagonal": true, "to_supertypes": true } });
    let both = read_and_planned::<Concat, 2>(both, [&top, &float])?;
    assert_eq!(
        both.column("a")?
            .dtype(),
        &DataType::Float64
    );
    // Python's `how` is not an arg: its four names are these two flags
    let python = registry().read("concat", &json!({ "how": "diagonal" }), Path::new(""));
    assert_eq!(
        python
            .err()
            .and_then(|fault| fault.at),
        Some("/how".into())
    );
    Ok(())
}

#[test]
fn concat_horizontal_puts_the_columns_side_by_side_and_fills_the_shorter_frame() -> Result {
    let left = df!("a" => [1i64, 2])?;
    let right = df!("b" => ["x"])?;
    let all = read_and_planned::<ConcatHorizontal, 2>(json!({}), [&left, &right])?;
    assert_eq!(all.get_column_names(), ["a", "b"]);
    assert_eq!(
        all.column("b")?
            .null_count(),
        1
    );
    // a name is that of one column
    assert!(read_and_planned::<ConcatHorizontal, 2>(json!({}), [&left, &left]).is_err());
    let strict = json!({ "options": { "strict": true } });
    assert!(read_and_planned::<ConcatHorizontal, 2>(strict, [&left, &right]).is_err());
    Ok(())
}
