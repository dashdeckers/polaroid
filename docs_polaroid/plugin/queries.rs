//! Helpers of the tests of kernel libraries: the built libraries, a frame, and both engines.

use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::env::current_exe;
use std::path::PathBuf;
use std::sync::Arc;

use polaroid_plugin::{Kernel, Kind};
use polars::prelude::*;

use crate::Result;

/// The two engines of Polars, in which every query runs.
pub const ENGINES: [Engine; 2] = [
    Engine::InMemory,
    Engine::Streaming,
];

/// The rows of the test frame, enough for the streaming engine to split them.
const ROWS: usize = 64;

/// The values in each row of a list column of the test frame.
const WIDTH: usize = 16;

/// Returns the library `name` that cargo built into `directory` of this test's profile.
pub fn built(
    directory: &str,
    name: &str,
) -> Result<PathBuf> {
    let exe = current_exe()?;
    let profile = exe
        .parent()
        .and_then(|deps| deps.parent())
        .ok_or("the test runs outside cargo's target directory")?;
    let path = profile
        .join(directory)
        .join(library_file(name));
    match path.is_file() {
        true => Ok(path),
        false => Err(format!(
            "{} is not built: run cargo test --workspace",
            path.display()
        )
        .into()),
    }
}

/// Returns the file name of the library `name` on this platform: `libname.so` on Linux.
pub fn library_file(name: &str) -> String {
    format!("{DLL_PREFIX}{name}{DLL_SUFFIX}")
}

/// Returns the column `kernel` gives of `inputs`, asked for the type it says of theirs.
pub fn called<K: Kernel>(
    kernel: &K,
    inputs: &[Series],
) -> PolarsResult<Series> {
    let dtypes = inputs
        .iter()
        .map(|input| input.dtype())
        .cloned()
        .collect::<Vec<_>>();
    kernel.call(inputs, &kernel.dtype(&dtypes)?)
}

/// Returns an expression that runs `kernel` on `inputs` in a query, as Polars runs its plugin.
pub fn expr<K: Kernel>(
    kernel: K,
    inputs: &[Expr],
) -> Expr {
    let kernel = Arc::new(kernel);
    let typed = Arc::clone(&kernel);
    let field = move |_: &Schema, fields: &[Field]| {
        let dtypes = fields
            .iter()
            .map(|field| field.dtype.clone())
            .collect::<Vec<_>>();
        Ok(Field::new(PlSmallStr::EMPTY, typed.dtype(&dtypes)?))
    };
    let call = move |columns: &mut [Column]| {
        let series = columns
            .iter()
            .map(|column| {
                column
                    .as_materialized_series()
                    .clone()
            })
            .collect::<Vec<_>>();
        called(kernel.as_ref(), &series).map(Column::from)
    };
    match K::KIND {
        Kind::Elementwise => map_multiple(call, inputs, field),
        Kind::ReturnsScalar => apply_multiple(call, inputs, field, true),
    }
}

/// Returns the rows of `plan`, collected by `engine`.
pub fn collected(
    plan: LazyFrame,
    engine: Engine,
) -> Result<DataFrame> {
    let plans = vec![plan.logical_plan];
    let mut frames = LazyFrame::collect_all_with_engine(plans, engine, OptFlags::default())?;
    frames
        .pop()
        .ok_or_else(|| "the plan gave no frame".into())
}

/// Returns a list column named `name` of `value(row, at)`; row 5 is null.
fn lists<T>(
    name: &str,
    value: impl Fn(usize, usize) -> Option<T>,
) -> Series
where
    Series: NamedFrom<Vec<Option<T>>, [Option<T>]>,
{
    let rows = (0..ROWS)
        .map(|row| {
            (row != 5).then(|| {
                let values = (0..WIDTH)
                    .map(|at| value(row, at))
                    .collect::<Vec<_>>();
                Series::new(PlSmallStr::EMPTY, values)
            })
        })
        .collect::<Vec<_>>();
    <Series as NamedFrom<_, [Option<Series>]>>::new(name.into(), rows)
}

/// Returns rows with the input columns of every kernel: a group key, signals, indices and gates.
pub fn frame() -> Result<DataFrame> {
    let key = (0..ROWS)
        .map(|row| (row % 4) as i64)
        .collect::<Vec<_>>();
    let signal = lists("signal", |row, at| {
        let value = ((row * 7 + at * 3) % 11) as f64 - 5.0 + 0.25 * at as f64;
        ((row, at) != (9, 3)).then_some(value)
    });
    let columns = vec![
        Column::new("key".into(), key),
        signal.into(),
        lists("index", |_, at| Some(at as f64)).into(),
        lists("x", |row, at| Some(at as f64 + row as f64 / 100.0)).into(),
        lists("xp", |_, at| Some(at as f64 * 1.1 - 1.0)).into(),
        lists("gate", |row, at| Some((row + at) % 3 != 0)).into(),
    ];
    Ok(DataFrame::new_infer_height(columns)?)
}
