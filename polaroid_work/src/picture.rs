//! One picture of a frame that has a column of them: made for the one row asked, in the view
//! and the size asked, with what it says under the cursor.

use std::slice;

use polaroid_core::{FrameId, Pipeline};
use polars::prelude::{AnyValue, Expr, col};
use serde_json::json;

use crate::answer::{Answer, Picture};
use crate::ask::Extent;
use crate::worker::Worker;

/// The arg that asks a block for what its pictures say, and the column it answers in.
const HOVER: &str = "hover";

impl Worker {
    /// Returns the picture in `column` of `row` of `frame`, by the pipeline of the newest
    /// collect and from the rows it keeps: that row alone is drawn, so one that cannot be
    /// drawn says why in its own place.
    pub(crate) fn picture(
        &self,
        frame: FrameId,
        column: &str,
        row: usize,
        view: Option<Extent>,
        size: Option<[u32; 2]>,
    ) -> Answer {
        let newest = &self.collected;
        let mut kept = self.session.kept();
        kept.remove(&frame);
        let plan = |pipeline: &Pipeline| {
            pipeline
                .plans_with(slice::from_ref(&frame), &kept)
                .pop()
                .ok_or_else(|| format!("'{frame}' has no plan"))
                .and_then(|plan| plan.map_err(|fault| fault.to_string()))
        };
        // a block that takes no view is drawn whole, as the collect planned it
        let drawn = self
            .shown(&frame, view, size)
            .and_then(|shown| plan(&shown).ok())
            .map_or_else(|| plan(&newest.pipeline), Ok)
            .and_then(|mut plan| {
                let says = plan
                    .collect_schema()
                    .is_ok_and(|columns| columns.contains(HOVER));
                let asked: Vec<Expr> = [column]
                    .into_iter()
                    .chain(says.then_some(HOVER))
                    .map(col)
                    .collect();
                plan.slice(row as i64, 1)
                    .select(asked)
                    .collect()
                    .map_err(|e| e.to_string())
            });
        let hover = drawn
            .as_ref()
            .ok()
            .and_then(|drawn| {
                let said = drawn
                    .column(HOVER)
                    .ok()?
                    .get(0)
                    .ok()?;
                serde_json::from_str(said.get_str()?).ok()
            });
        let bytes = drawn.and_then(|drawn| {
            let cell = drawn
                .column(column)
                .and_then(|pictures| pictures.get(0));
            match cell {
                Ok(AnyValue::Binary(bytes)) => Ok(bytes.to_vec()),
                Ok(AnyValue::BinaryOwned(bytes)) => Ok(bytes),
                Ok(AnyValue::Null) => Err("this row has no picture".to_owned()),
                Ok(other) => Err(format!(
                    "`{column}` holds no pictures, but {}",
                    other.dtype()
                )),
                Err(_) => Err(format!("there is no row {row}")),
            }
        });
        Answer::Picture(Picture {
            revision: newest.revision,
            frame,
            row,
            view,
            size,
            bytes,
            hover,
        })
    }

    /// Returns the pipeline of the newest collect with the node of `frame` asked to draw `view`
    /// as large as `size` and to say where its points are; none where its block takes not all.
    fn shown(
        &self,
        frame: &FrameId,
        view: Option<Extent>,
        size: Option<[u32; 2]>,
    ) -> Option<Pipeline> {
        let [width, height] = size.map_or([None; 2], |size| size.map(Some));
        let asked = [
            (HOVER, Some(json!(true))),
            ("view", view.map(|view| json!(view))),
            ("width", width.map(|wide| json!(wide))),
            ("height", height.map(|tall| json!(tall))),
        ];
        let asked = asked
            .into_iter()
            .filter_map(|(arg, asked)| Some((arg.to_owned(), asked?)));
        self.collected
            .pipeline
            .given(&self.registry, &frame.node, asked.collect())
    }
}
