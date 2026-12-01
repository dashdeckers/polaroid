//! The plan of a plot: the rows of each figure gathered, and a column `plot` of their pictures.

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
    Schema,
    all,
    as_struct,
    col,
};

use crate::columns::{Columns, columns, kept};
use crate::draw::{Row, guarded, pictured};
use crate::spec::{Figures, Plot};
use crate::valid::valid;
use crate::value::Value;
use crate::{Error, PLOT};

/// Returns the rows of each figure of `frame`, whose columns are `schema`, with their pictures.
pub fn plan(
    plot: &Plot,
    frame: LazyFrame,
    schema: &Schema,
) -> Result<LazyFrame, Error> {
    valid(plot)?;
    if schema.contains(PLOT) {
        return Err(Error::of(
            "the frame has a column `plot` already: drop or rename it above the plot",
        ));
    }
    let plot_columns = columns(plot, schema)?;
    let rows = match &plot.figures {
        Figures::Row => frame.with_columns(&plot_columns.exprs),
        Figures::By(by) => frame
            .group_by_stable(by)
            .agg(&plot_columns.exprs),
    };
    Ok(with_pictures(rows, plot.clone(), plot_columns))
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
                .map_err(|error| fault(error, number))?;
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

/// Returns `error` of drawing row `row` as Polars' error, naming the row and the field, if one.
fn fault(
    error: Error,
    row: usize,
) -> PolarsError {
    let text = match error.at {
        Some(at) => format!("row {row}, `{at}`: {}", error.why),
        None => format!("row {row}: {}", error.why),
    };
    PolarsError::ComputeError(text.into())
}
