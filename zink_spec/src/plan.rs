//! The plan of a plot: the rows of each figure gathered, and a column `plot` of their pictures;
//! a plot that asks for it adds a column `hover` of what each picture says under the cursor.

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
    StringChunkedBuilder,
    StructChunked,
    all,
    as_struct,
    col,
    len,
};

use crate::columns::{Columns, columns, kept};
use crate::draw::{Row, guarded, pictured};
use crate::spec::{Figures, Plot};
use crate::valid::valid;
use crate::value::Value;
use crate::{Error, HOVER, PLOT};

/// Returns the rows of each figure of `frame`, whose columns are `schema`, with their pictures.
pub fn plan(
    plot: &Plot,
    frame: LazyFrame,
    schema: &Schema,
) -> Result<LazyFrame, Error> {
    valid(plot)?;
    let added = [
        (PLOT, true),
        (HOVER, plot.hover),
    ];
    if let Some((name, _)) = added
        .into_iter()
        .find(|(name, is_added)| *is_added && schema.contains(name))
    {
        return Err(Error::of(format!(
            "the frame has a column `{name}` already: drop or rename it above the plot"
        )));
    }
    let plot_columns = columns(plot, schema)?;
    let rows = match &plot.figures {
        Figures::Row => frame.with_columns(&plot_columns.exprs),
        Figures::By(by) => frame
            .group_by_stable(by)
            // with no keys Polars makes one group of a frame of no rows
            .having(len().gt(0))
            .agg(&plot_columns.exprs),
    };
    Ok(with_pictures(rows, plot.clone(), plot_columns))
}

/// Returns `rows` with `plot`: a struct of row number and kept values, then that row's picture
/// and what it says, each a column of its own.
fn with_pictures(
    rows: LazyFrame,
    plot: Plot,
    columns: Columns,
) -> LazyFrame {
    let is_said = plot.hover;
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
        let mut said = StringChunkedBuilder::new(HOVER.into(), index.len());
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
            let (picture, hover) = guarded(|| pictured(&plot, &columns, &row))
                .map_err(|error| fault(error, number))?;
            built.append_value(picture);
            said.append_option(hover);
        }
        let both = [
            built
                .finish()
                .into_column(),
            said.finish()
                .into_column(),
        ];
        Ok(StructChunked::from_columns(PLOT.into(), index.len(), &both)?.into_column())
    };
    let both = |_: &_, _: &[Field]| {
        let fields = vec![
            Field::new(PLOT.into(), DataType::Binary),
            Field::new(HOVER.into(), DataType::String),
        ];
        Ok(Field::new(PLOT.into(), DataType::Struct(fields)))
    };
    let made = |name| {
        col(PLOT)
            .struct_()
            .field_by_name(name)
    };
    let hover = is_said.then(|| made(HOVER));
    rows.with_row_index(PLOT, None)
        .with_column(as_struct(packed).alias(PLOT))
        .with_column(
            col(PLOT)
                .map_many(pictures, &inputs, both)
                .alias(PLOT),
        )
        .select(
            [
                all()
                    .exclude_cols([PLOT])
                    .as_expr(),
                made(PLOT),
            ]
            .into_iter()
            .chain(hover)
            .collect::<Vec<_>>(),
        )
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
