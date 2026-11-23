//! Loading a found plugin: Polars loads its library, which describes itself, and that is checked.

use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::Arc;

use polaroid_plugin::{Description, KernelDescription, Kind};
use polars::prelude::{DataFrame, IntoLazy, lit};

use crate::exports::{PREFIX, exports};
use crate::kernel::{Kernel, called};
use crate::plugin::{Plugin, RULE, Refused, is_name};

/// A plugin that Polars has loaded: its name and its kernels.
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    name: String,
    kernels: Vec<Kernel>,
}

impl Plugin {
    /// Loads the plugin through Polars with its kernels, none for groups alone, or why not.
    pub fn load(&self) -> Result<Loaded, Refused> {
        self.loaded()
            .map_err(|reason| Refused {
                path: self
                    .directory
                    .clone(),
                reason,
                plugin: Some(self.name.clone()),
            })
    }

    /// Reads the exports again, asks the library for its description, and checks it.
    fn loaded(&self) -> Result<Loaded, String> {
        let Some(library) = &self.library else {
            return Ok(Loaded {
                name: self.name.clone(),
                kernels: Vec::new(),
            });
        };
        let exported = exports(Path::new(library))?;
        let description = described(library)?;
        if description.name != self.name {
            let named = &description.name;
            return Err(format!(
                "is named `{}`, but its library describes the plugin `{named}`",
                self.name
            ));
        }
        if description.polars != polars::VERSION {
            let (built, used) = (&description.polars, polars::VERSION);
            return Err(format!(
                "was built with Polars {built}, and polaroid uses Polars {used}"
            ));
        }
        if !description.unwinds {
            return Err("was built to abort on a panic, which would end polaroid: \
                 build it with `panic = \"unwind\"` in its Cargo profile"
                .to_string());
        }
        for kernel in &description.kernels {
            checked(kernel, &exported)?;
        }
        Ok(Loaded {
            name: description.name,
            kernels: description
                .kernels
                .into_iter()
                .map(|kernel| Kernel::new(kernel, library))
                .collect(),
        })
    }
}

impl Loaded {
    /// Returns the plugin's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the plugin's kernels, in the order its library describes them.
    pub fn kernels(&self) -> &[Kernel] {
        &self.kernels
    }

    /// Returns the kernel named `name`, if the plugin has it.
    pub fn kernel(
        &self,
        name: &str,
    ) -> Option<&Kernel> {
        self.kernels
            .iter()
            .find(|kernel| {
                kernel
                    .description()
                    .name
                    == name
            })
    }
}

/// Returns the description that the library at `library` returns through Polars, or why not.
fn described(library: &str) -> Result<Description, String> {
    let call = called(
        library,
        "describe",
        Kind::ReturnsScalar,
        &[lit(0)],
        Arc::from([]),
    );
    let plan = DataFrame::empty()
        .lazy()
        .select([call.alias("description")]);
    let rows = catch_unwind(AssertUnwindSafe(|| plan.collect()))
        .map_err(|_| "does not load: Polars panicked while it loaded the library".to_string())?
        .map_err(|error| {
            let text = error.to_string();
            format!(
                "does not load: {}",
                text.lines()
                    .next()
                    .unwrap_or_default()
            )
        })?;
    let texts = rows
        .column("description")
        .and_then(|column| column.str())
        .map(|texts| {
            texts
                .iter()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let [Some(text)] = texts.as_slice() else {
        return Err("does not describe itself in one text".to_string());
    };
    serde_json::from_str(text).map_err(|error| {
        format!(
            "has a description that does not read, as a library built with another \
             `polaroid_plugin` has: build it again with this polaroid's ({error})"
        )
    })
}

/// Checks that `kernel` has a kernel name, and both its symbols among `exported`.
fn checked(
    kernel: &KernelDescription,
    exported: &BTreeSet<String>,
) -> Result<(), String> {
    let name = kernel.name.as_str();
    if !is_name(name) {
        return Err(format!(
            "describes the kernel `{name}`, which is not a kernel name: {RULE}"
        ));
    }
    let symbols = [
        name.to_string(),
        format!("field_{name}"),
    ];
    match symbols
        .iter()
        .find(|symbol| !exported.contains(*symbol))
    {
        Some(missing) => Err(format!(
            "describes the kernel `{name}` and does not export `{PREFIX}{missing}`"
        )),
        None => Ok(()),
    }
}
