//! A kernel of a loaded plugin, and the Polars expression that calls it.

use std::sync::Arc;

use polaroid_plugin::{KernelDescription, Kind};
use polars::prelude::{Expr, PlSmallStr, PolarsResult, polars_err};
use polars_plan::prelude::{FunctionExpr, FunctionOptions};
use serde::Serialize;
use serde_pickle::SerOptions;

/// A kernel of a loaded plugin: its description, and the library Polars calls it in.
#[derive(Debug, Clone, PartialEq)]
pub struct Kernel {
    /// The kernel as its library describes it: its name, its kind and the schema of its kwargs.
    description: KernelDescription,
    /// The absolute path of the library, as the text Polars loaded it by.
    library: PlSmallStr,
}

impl Kernel {
    /// Returns the kernel `description` describes, of the library at `library`.
    pub(crate) fn new(
        description: KernelDescription,
        library: &str,
    ) -> Self {
        Self {
            description,
            library: library.into(),
        }
    }

    /// Returns the kernel as its library describes it.
    pub fn description(&self) -> &KernelDescription {
        &self.description
    }

    /// Returns an expression that calls the kernel on `inputs` with `kwargs`, flagged by its kind.
    pub fn call(
        &self,
        inputs: &[Expr],
        kwargs: &impl Serialize,
    ) -> PolarsResult<Expr> {
        let name = &self
            .description
            .name;
        let kwargs = serde_pickle::to_vec(kwargs, SerOptions::new())
            .map_err(|error| polars_err!(ComputeError: "{name}: kwargs do not pickle: {error}"))?;
        Ok(called(
            &self.library,
            name,
            self.description
                .kind,
            inputs,
            kwargs.into(),
        ))
    }
}

/// Returns an expression that calls `symbol` of `library` on `inputs`, flagged from `kind`.
pub(crate) fn called(
    library: &str,
    symbol: &str,
    kind: Kind,
    inputs: &[Expr],
    kwargs: Arc<[u8]>,
) -> Expr {
    let flags = match kind {
        Kind::Elementwise => FunctionOptions::elementwise(),
        Kind::ReturnsScalar => FunctionOptions::aggregation(),
    };
    Expr::Function {
        input: inputs.to_vec(),
        function: FunctionExpr::FfiPlugin {
            flags,
            lib: library.into(),
            symbol: symbol.into(),
            kwargs,
        },
    }
}
