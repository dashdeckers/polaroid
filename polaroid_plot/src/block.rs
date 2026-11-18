//! The block `plot`: the rows of each figure gathered, and a column `plot` of their images.

use std::sync::Arc;

use polaroid_core::{Block, Input, Refusal};
use polars::prelude::{
    BinaryChunked,
    Column,
    DataType,
    ExplodeOptions,
    Expr,
    Field,
    IntoColumn,
    LazyFrame,
    NewChunkedArray,
    PlSmallStr,
    PolarsError,
    PolarsResult,
    all,
    col,
};

use crate::draw::{Row, figure, values_of};
use crate::image::image;
use crate::shapes::{Shapes, shapes};
use crate::spec::{Figures, Plot};
use crate::valid::valid;

/// The name of the column of pictures.
const PLOT: &str = "plot";

impl Block for Plot {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    /// Refuses a size, colour, axis or opacity that cannot be drawn, at its field.
    fn valid(&self) -> Result<(), Refusal> {
        valid(self)
    }

    /// Gathers the rows of each figure and adds the column `plot`, refused if the frame has one.
    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        if input
            .columns
            .contains(PLOT)
        {
            return Err(Refusal::of(
                "the frame has a column `plot` already: drop or rename it above the plot",
            ));
        }
        let shapes = shapes(self, &input.columns)?;
        let rows = gather(self, input.frame, &shapes);
        Ok([drawn(rows, self, shapes)])
    }
}

/// Returns a row of channels for each figure, and the values of each key over the whole frame.
fn gather(
    plot: &Plot,
    frame: LazyFrame,
    shapes: &Shapes,
) -> LazyFrame {
    let rows = match &plot.figures {
        Figures::Row => frame.with_columns(&shapes.exprs),
        Figures::By(by) => frame
            .group_by_stable(by)
            .agg(&shapes.exprs),
    };
    let flat = ExplodeOptions {
        empty_as_null: false,
        keep_nulls: false,
    };
    let values: Vec<Expr> = shapes
        .keys
        .iter()
        .map(|(name, depth)| {
            (0..*depth)
                .fold(col(name.clone()), |values, _| values.explode(flat))
                .unique_stable()
                .implode(true)
                .alias(values_of(name))
        })
        .collect();
    rows.with_columns(values)
}

/// Returns `rows` with the column `plot`: each row drawn alone, a fault naming the row and arg.
fn drawn(
    rows: LazyFrame,
    plot: &Plot,
    shapes: Shapes,
) -> LazyFrame {
    let names: Vec<PlSmallStr> = shapes
        .columns
        .iter()
        .cloned()
        .chain(
            shapes
                .keys
                .iter()
                .map(|(name, _)| values_of(name).into()),
        )
        .collect();
    let inputs: Vec<Expr> = names
        .iter()
        .map(|name| col(name.clone()))
        .collect();
    let (plot, shapes) = (Arc::new(plot.clone()), Arc::new(shapes));
    let images = move |columns: &mut [Column]| -> PolarsResult<Column> {
        let Some((index, read)) = columns.split_first() else {
            return Err(PolarsError::NoData("no rows to draw".into()));
        };
        let column = |name: &str| {
            names
                .iter()
                .position(|known| known == name)
                .and_then(|i| read.get(i))
                .ok_or_else(|| {
                    PolarsError::ColumnNotFound(
                        name.to_owned()
                            .into(),
                    )
                })
        };
        let mut pictures = Vec::with_capacity(index.len());
        for (i, number) in index
            .idx()?
            .iter()
            .enumerate()
        {
            let row = Row::read(&shapes, column, i)?;
            let picture = figure(&plot, &row)
                .and_then(|figure| image(&plot, &figure))
                .map_err(|refusal| fault(refusal, number.unwrap_or_default() as usize))?;
            pictures.push(picture);
        }
        Ok(BinaryChunked::from_iter_values(
            PLOT.into(),
            pictures
                .iter()
                .map(Vec::as_slice),
        )
        .into_column())
    };
    let binary = |_: &_, _: &[Field]| Ok(Field::new(PLOT.into(), DataType::Binary));
    rows.with_row_index(PLOT, None)
        .with_column(
            col(PLOT)
                .map_many(images, &inputs, binary)
                .alias(PLOT),
        )
        .select([
            all()
                .exclude_cols([PLOT])
                .as_expr(),
            col(PLOT),
        ])
}

/// Returns Polars' error for a refused row, its text naming the row and the arg.
fn fault(
    refusal: Refusal,
    row: usize,
) -> PolarsError {
    let text = match refusal.at {
        Some(at) => format!("row {row}, `{}`: {}", at.as_str(), refusal.why),
        None => format!("row {row}: {}", refusal.why),
    };
    PolarsError::ComputeError(text.into())
}
