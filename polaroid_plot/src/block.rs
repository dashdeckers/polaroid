//! The block `plot`: the rows of each figure gathered, and a column `plot` of their pictures.

use polaroid_core::{Block, Input, Refusal};
use polars::prelude::{
    BinaryChunkedBuilder,
    Column,
    DataType,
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
use crate::columns::{Columns, columns, kept};
use crate::draw::{Row, guarded, pictured};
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
        let plot_columns = columns(self, &input.columns)?;
        let rows = match &self.figures {
            Figures::Row => input
                .frame
                .with_columns(&plot_columns.exprs),
            Figures::By(by) => input
                .frame
                .group_by_stable(by)
                .agg(&plot_columns.exprs),
        };
        Ok([with_pictures(
            rows,
            self.clone(),
            plot_columns,
        )])
    }
}

/// Returns `rows` with `plot`: a struct of row number and kept values, then that row's picture.
fn with_pictures(
    rows: LazyFrame,
    plot: Plot,
    columns: Columns,
) -> LazyFrame {
    let packed: Vec<Expr> = std::iter::once(col(PLOT))
        .chain(kept(&columns.kept))
        .collect();
    let inputs: Vec<Expr> = columns
        .outputs
        .iter()
        .map(|name| col(name.clone()))
        .collect();
    let pictures = move |given: &mut [Column]| -> PolarsResult<Column> {
        let Some((packed, read)) = given.split_first() else {
            return Err(PolarsError::NoData("no rows to draw".into()));
        };
        let packed = packed.struct_()?;
        let kept = (0..columns.kept.len())
            .map(|i| Ok(Column::from(packed.field_by_name(&i.to_string())?)))
            .collect::<PolarsResult<Vec<_>>>()?;
        let column = |name: &str| {
            columns
                .outputs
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
        let mut built = BinaryChunkedBuilder::new(PLOT.into(), index.len());
        for (i, number) in index
            .idx()?
            .iter()
            .enumerate()
        {
            let values = kept
                .iter()
                .map(|values| Value::of(values, i))
                .collect::<PolarsResult<Vec<_>>>()?;
            let row = Row::read(&columns, column, i, values)?;
            let number = number.map_or(i, |number| usize::try_from(number).unwrap_or(i));
            let picture = guarded(|| pictured(&plot, &columns, &row))
                .map_err(|refusal| fault(refusal, number))?;
            built.append_value(picture);
        }
        Ok(built
            .finish()
            .into_column())
    };
    let binary = |_: &_, _: &[Field]| Ok(Field::new(PLOT.into(), DataType::Binary));
    rows.with_row_index(PLOT, None)
        .with_column(as_struct(packed).alias(PLOT))
        .with_column(
            col(PLOT)
                .map_many(pictures, &inputs, binary)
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
