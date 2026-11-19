//! The block `plot`: the rows of each figure gathered, and a column `plot` of their images.

use std::collections::BTreeMap;

use polaroid_core::{Block, Input, Refusal, caught};
use polars::prelude::{
    BinaryChunkedBuilder,
    Column,
    DataType,
    ExplodeOptions,
    Expr,
    Field,
    IntoColumn,
    LazyFrame,
    PolarsError,
    PolarsResult,
    all,
    as_struct,
    col,
};

use crate::PLOT;
use crate::draw::{Row, figure};
use crate::image::image;
use crate::shapes::{Shapes, shapes};
use crate::spec::{Figures, Plot};
use crate::valid::valid;
use crate::value::Value;

impl Block for Plot {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    /// Refuses, at its field, what of the args alone cannot be drawn.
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
        let rows = match &self.figures {
            Figures::Row => input
                .frame
                .with_columns(&shapes.exprs),
            Figures::By(by) => input
                .frame
                .group_by_stable(by)
                .agg(&shapes.exprs),
        };
        Ok([drawn(
            rows,
            self.clone(),
            shapes,
        )])
    }
}

/// Returns `rows` with `plot`: a struct of row number and keys' values, then that row's picture.
fn drawn(
    rows: LazyFrame,
    plot: Plot,
    shapes: Shapes,
) -> LazyFrame {
    let flat = ExplodeOptions {
        empty_as_null: false,
        keep_nulls: false,
    };
    let packed: Vec<Expr> = std::iter::once(col(PLOT))
        .chain(
            shapes
                .keys
                .iter()
                .map(|(name, depth)| {
                    (0..*depth)
                        .fold(col(name.clone()), |values, _| values.explode(flat))
                        .unique_stable()
                        .implode(true)
                        .alias(name.clone())
                }),
        )
        .collect();
    let inputs: Vec<Expr> = shapes
        .columns
        .iter()
        .map(|name| col(name.clone()))
        .collect();
    let images = move |columns: &mut [Column]| -> PolarsResult<Column> {
        let Some((packed, read)) = columns.split_first() else {
            return Err(PolarsError::NoData("no rows to draw".into()));
        };
        let packed = packed.struct_()?;
        let keys = shapes
            .keys
            .iter()
            .map(|(name, _)| Ok((name.clone(), Column::from(packed.field_by_name(name)?))))
            .collect::<PolarsResult<Vec<_>>>()?;
        let column = |name: &str| {
            shapes
                .columns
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
        let index = packed.field_by_name(PLOT)?;
        let mut pictures = BinaryChunkedBuilder::new(PLOT.into(), index.len());
        for (i, number) in index
            .idx()?
            .iter()
            .enumerate()
        {
            let values = keys
                .iter()
                .map(|(name, values)| Ok((name.clone(), Value::of(values, i)?)))
                .collect::<PolarsResult<BTreeMap<_, _>>>()?;
            let row = Row::read(&shapes, column, i, values)?;
            let number = number.map_or(i, |number| usize::try_from(number).unwrap_or(i));
            let picture =
                caught(|| figure(&plot, &shapes, &row).and_then(|figure| image(&plot, &figure)))
                    .map_err(|panic| Refusal::of(format!("a panic while drawing: {}", panic.why)))
                    .and_then(|drawn| drawn)
                    .map_err(|refusal| fault(refusal, number))?;
            pictures.append_value(picture);
        }
        Ok(pictures
            .finish()
            .into_column())
    };
    let binary = |_: &_, _: &[Field]| Ok(Field::new(PLOT.into(), DataType::Binary));
    rows.with_row_index(PLOT, None)
        .with_column(as_struct(packed).alias(PLOT))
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
