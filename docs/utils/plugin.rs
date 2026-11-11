//! Calling the kernels through the library Polars loads, as py-polars and polaroid call them.

mod agg_lists;
mod describe;
mod kernels;
mod kwargs;
mod panics;
mod refusals;
mod schemas;
mod symbols;

use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::env::current_exe;
use std::path::PathBuf;

use polaroid_plugin::{Kernel, Kind};
use polars::prelude::*;
use polars_plan::prelude::{FunctionExpr, FunctionOptions};
use serde_json::Value;
use serde_pickle::SerOptions;

use crate::Result;

/// The rows of the test frame, enough for the streaming engine to split them.
const ROWS: usize = 64;

/// The values in each row of a list column of the test frame.
const WIDTH: usize = 16;

/// Returns the library `name` that cargo built into `directory` of this test's profile.
fn built(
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
        .join(format!("{DLL_PREFIX}{name}{DLL_SUFFIX}"));
    match path.is_file() {
        true => Ok(path),
        false => Err(format!(
            "{} is not built: run cargo test --workspace",
            path.display()
        )
        .into()),
    }
}

/// Returns the path of this crate's loadable library, which cargo builds before the tests.
fn library() -> Result<PathBuf> {
    built("deps", "polaroid_utils")
}

/// Returns an expression that calls `symbol` of `library` on `inputs`, flagged from `kind`.
fn called(
    library: PathBuf,
    symbol: &str,
    kind: Kind,
    kwargs: Vec<u8>,
    inputs: &[Expr],
) -> Result<Expr> {
    let flags = match kind {
        Kind::Elementwise => FunctionOptions::elementwise(),
        Kind::ReturnsScalar => FunctionOptions::aggregation(),
    };
    let lib = library
        .to_str()
        .ok_or("the library's path is not UTF-8")?;
    let function = FunctionExpr::FfiPlugin {
        flags,
        lib: lib.into(),
        symbol: symbol.into(),
        kwargs: kwargs.into(),
    };
    Ok(Expr::Function {
        input: inputs.to_vec(),
        function,
    })
}

/// Returns an expression that calls the kernel `K` of the library with `kwargs` on `inputs`.
fn plugin<K: Kernel>(
    kwargs: &Value,
    inputs: &[Expr],
) -> Result<Expr> {
    called(library()?, K::NAME, K::KIND, pickled(kwargs)?, inputs)
}

/// Returns how Polars words an error of the library whose message is `message`.
fn failed(message: &str) -> String {
    format!("the plugin failed with message: {message}")
}

/// Returns `kwargs` as the pickle a caller sends.
fn pickled(kwargs: &Value) -> Result<Vec<u8>> {
    Ok(serde_pickle::to_vec(kwargs, SerOptions::new())?)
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
fn frame() -> Result<DataFrame> {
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
