//! A kernel library's description of itself, and the kernel `describe` that returns it to a caller.

use std::marker::PhantomData;

use polars::prelude::{DataType, Field, NamedFrom, PlSmallStr, PolarsResult, Series, polars_err};
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::kernel::{Kernel, Kind};

/// A kernel library as it describes itself: its name, how it was built, and its kernels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Description {
    /// The name polaroid finds the library by.
    pub name: String,
    /// The version of Polars the library was built with.
    pub polars: String,
    /// Every kernel the library exports, `describe` aside.
    pub kernels: Vec<KernelDescription>,
    /// True if the library was built to unwind on a panic, so that a kernel's panic is caught.
    pub unwinds: bool,
}

/// A kernel as its library describes it: its name, its kind, its inputs and its kwargs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KernelDescription {
    /// The name of the kernel, which its two symbols carry.
    pub name: String,
    /// The kind of the kernel, from which a caller sets the flags.
    pub kind: Kind,
    /// The names of the kernel's inputs, in the order they are given.
    pub inputs: Vec<String>,
    /// The JSON schema of the kernel's kwargs, whole on its own with its own `$defs`.
    pub kwargs: Value,
}

/// A kernel library: the name polaroid finds it by, and the kernels it exports.
pub trait Library: 'static {
    /// The name polaroid finds the library by.
    const NAME: &'static str;

    /// Returns the description of every kernel the library exports, `describe` aside.
    fn kernels() -> Vec<KernelDescription>;
}

/// The kernel `describe` of the library `L`, which returns its description as one JSON text.
#[derive(Deserialize, JsonSchema)]
pub struct Describe<L> {
    /// The library described; the kernel reads no kwargs.
    #[serde(skip)]
    library: PhantomData<fn() -> L>,
}

impl Description {
    /// Returns the description of the library `L` as it was built: its Polars, and if it unwinds.
    pub fn of<L: Library>() -> Self {
        Self {
            name: L::NAME.into(),
            polars: polars::VERSION.into(),
            kernels: L::kernels(),
            unwinds: cfg!(panic = "unwind"),
        }
    }
}

impl KernelDescription {
    /// Returns the description of the kernel `K`.
    pub fn of<K: Kernel>() -> Self {
        let kwargs = SchemaSettings::draft2020_12()
            .into_generator()
            .into_root_schema_for::<K>();
        Self {
            name: K::NAME.into(),
            kind: K::KIND,
            inputs: K::INPUTS
                .iter()
                .map(ToString::to_string)
                .collect(),
            kwargs: kwargs.to_value(),
        }
    }
}

impl<L: Library> Kernel for Describe<L> {
    const NAME: &'static str = "describe";
    const KIND: Kind = Kind::ReturnsScalar;
    const INPUTS: &'static [&'static str] = &[];

    fn field(
        &self,
        _: &[Field],
    ) -> PolarsResult<Field> {
        Ok(Field::new(PlSmallStr::EMPTY, DataType::String))
    }

    fn call(
        &self,
        _: &[Series],
    ) -> PolarsResult<Series> {
        let text = serde_json::to_string(&Description::of::<L>())
            .map_err(|error| polars_err!(ComputeError: "describe: {error}"))?;
        Ok(Series::new(PlSmallStr::EMPTY, [text]))
    }
}
