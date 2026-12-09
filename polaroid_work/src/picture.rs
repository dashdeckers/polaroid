//! One picture of a frame that has a column of them: made for the one row asked.

use std::slice;

use polaroid_core::FrameId;
use polars::prelude::{AnyValue, col};

use crate::answer::{Answer, Picture};
use crate::worker::Worker;

impl Worker {
    /// Returns the picture in `column` of `row` of `frame`, by the pipeline of the newest
    /// collect and from the rows it keeps: that row alone is drawn, so one that cannot be
    /// drawn says why in its own place.
    pub(crate) fn picture(
        &self,
        frame: FrameId,
        column: &str,
        row: usize,
    ) -> Answer {
        let newest = &self.collected;
        let kept = self.session.kept();
        let plan = newest
            .pipeline
            .plans_with(slice::from_ref(&frame), &kept)
            .pop();
        let bytes = plan
            .ok_or_else(|| format!("'{frame}' has no plan"))
            .and_then(|plan| plan.map_err(|fault| fault.to_string()))
            .and_then(|plan| {
                plan.slice(row as i64, 1)
                    .select([col(column)])
                    .collect()
                    .map_err(|e| e.to_string())
            })
            .and_then(|drawn| {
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
            bytes,
            hover: None,
        })
    }
}
