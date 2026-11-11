//! Loading a found plugin: Polars loads its library, which describes itself, and that is checked.

use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::Arc;

use polaroid_plugin::{Description, KernelDescription, Kind};
use polars::prelude::{DataFrame, IntoLazy, lit};

use crate::exports::{PREFIX, exports};
use crate::find::{Plugin, RULE, Refused, is_name};
use crate::kernel::{Kernel, called};

/// A plugin that Polars has loaded: its name and its kernels.
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    /// The plugin's name, which its directory and its description share.
    name: String,
    /// The plugin's kernels, in the order its library describes them.
    kernels: Vec<Kernel>,
}

impl Plugin {
    /// Loads the plugin through Polars and returns it with its kernels, or why it is refused.
    pub fn load(&self) -> Result<Loaded, Refused> {
        self.loaded()
            .map_err(|reason| Refused {
                path: self
                    .directory
                    .clone(),
                reason,
            })
    }

    /// Reads the exports again, asks the library for its description, and checks it.
    fn loaded(&self) -> Result<Loaded, String> {
        let exported = exports(Path::new(&self.library))?;
        let description = described(&self.library)?;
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
        let mut seen = BTreeSet::new();
        for kernel in &description.kernels {
            checked(kernel, &mut seen, &exported)?;
        }
        Ok(Loaded {
            name: description.name,
            kernels: description
                .kernels
                .into_iter()
                .map(|kernel| Kernel::new(kernel, &self.library))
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
    let text = rows
        .column("description")
        .and_then(|column| column.str())
        .ok()
        .and_then(|texts| texts.get(0))
        .ok_or("does not describe itself in one text")?;
    serde_json::from_str(text)
        .map_err(|error| format!("has a description that does not read: {error}"))
}

/// Checks that `kernel` has a kernel name, not seen before, and both its symbols in `exported`.
fn checked<'a>(
    kernel: &'a KernelDescription,
    seen: &mut BTreeSet<&'a str>,
    exported: &BTreeSet<String>,
) -> Result<(), String> {
    let name = kernel.name.as_str();
    if name == "describe" {
        return Err("describes a kernel `describe`, a name kept for the description".to_string());
    }
    if !is_name(name) {
        return Err(format!(
            "describes the kernel `{name}`, which is not a kernel name: {RULE}"
        ));
    }
    if !seen.insert(name) {
        return Err(format!("describes the kernel `{name}` twice"));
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
