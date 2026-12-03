//! What a column holds, for a form that offers it: a small query beside a collect, nothing kept.

use std::collections::HashMap;
use std::slice;

use polaroid_core::{FrameId, Pipeline};
use polars::prelude::*;
use serde_json::{Map, Value};

use crate::answer::Holds;
use crate::ask::Fact;

/// The most distinct values of a column a form is offered, as the old editor's.
const MOST: usize = 200;

/// Returns what the column of `fact` holds, read from `kept` where it can be; none if it fails.
pub(crate) fn holds(
    pipeline: &Pipeline,
    kept: &HashMap<FrameId, DataFrame>,
    fact: &Fact,
) -> Option<Holds> {
    let plan = pipeline
        .plans_with(slice::from_ref(&fact.frame), kept)
        .pop()?
        .ok()?;
    let column = col(fact.column.as_str());
    let asked = match fact.is_range {
        true => vec![
            column
                .clone()
                .min()
                .alias("least"),
            column
                .max()
                .alias("most"),
        ],
        false => vec![
            column
                .drop_nulls()
                .unique()
                .sort(SortOptions::default())
                .head(Some(MOST))
                .alias("value"),
        ],
    };
    let found = plan
        .select(asked)
        .collect()
        .ok()?;
    let mut rows = json(found)?.into_iter();
    Some(match fact.is_range {
        true => {
            let mut row = rows.next()?;
            Holds::Range {
                least: row.remove("least")?,
                most: row.remove("most")?,
            }
        }
        false => Holds::Values(
            rows.filter_map(|mut row| row.remove("value"))
                .collect(),
        ),
    })
}

/// Returns the rows of `frame` as Polars writes them in JSON, an object each.
fn json(mut frame: DataFrame) -> Option<Vec<Map<String, Value>>> {
    let mut bytes = Vec::new();
    JsonWriter::new(&mut bytes)
        .with_json_format(JsonFormat::Json)
        .finish(&mut frame)
        .ok()?;
    serde_json::from_slice(&bytes).ok()
}
