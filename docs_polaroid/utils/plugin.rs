//! Calling the kernels through the library Polars loads, as py-polars and polaroid call them.

mod agg_lists;
mod describe;
mod kernels;
mod kwargs;
mod panics;
mod promise;
mod refusals;
mod schemas;
mod symbols;

use std::path::PathBuf;

use polaroid_plugin::{Kernel, Kind};
use polars::prelude::*;
use polars_plan::prelude::{FunctionExpr, FunctionOptions};
use serde_json::Value;
use serde_pickle::SerOptions;

use crate::Result;
use crate::shared::queries::{built, frame};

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
