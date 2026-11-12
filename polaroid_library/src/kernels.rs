//! The kernel table of the core: each kernel of a loaded plugin, and why each other plugin is not.

use polaroid_core::Kernels;
use polaroid_core::kernels::{self as table, Entry, refused};

use crate::kernel::Kernel;
use crate::load::Loaded;
use crate::plugin::{Found, Refused};

/// Returns the table of `found` after `loads`: each kernel as `<plugin>.<kernel>`, else the reason.
pub fn kernels(
    found: &Found,
    loads: &[Result<Loaded, Refused>],
) -> Kernels {
    let is_loaded = |name: &str| {
        loads
            .iter()
            .any(|load| match load {
                Ok(loaded) => loaded.name() == name,
                Err(refusal) => {
                    refusal
                        .plugin
                        .as_deref()
                        == Some(name)
                }
            })
    };
    let unloaded = found
        .plugins
        .iter()
        .filter(|plugin| !is_loaded(plugin.name()))
        .map(|plugin| {
            let name = plugin.name();
            refused(name, format!("the plugin `{name}` is found and not loaded"))
        });
    let lost = found
        .refused
        .iter()
        .filter(|refusal| {
            !found
                .plugins
                .iter()
                .any(|plugin| {
                    refusal
                        .plugin
                        .as_deref()
                        == Some(plugin.name())
                })
        });
    let refusals = lost
        .chain(
            loads
                .iter()
                .filter_map(|load| load.as_ref().err()),
        )
        .filter_map(|refusal| {
            let name = refusal
                .plugin
                .as_deref()?;
            Some(refused(
                name,
                format!("the plugin `{name}` {}", refusal.reason),
            ))
        });
    let called = loads
        .iter()
        .flatten()
        .flat_map(|loaded| {
            loaded
                .kernels()
                .iter()
                .map(|kernel| entry(loaded.name(), kernel))
        });
    Kernels::new(
        unloaded
            .chain(refusals)
            .chain(called),
    )
}

/// Returns the entry of `kernel` of the plugin `plugin`, whose call builds Polars' plugin call.
fn entry(
    plugin: &str,
    kernel: &Kernel,
) -> Entry {
    let description = kernel.description();
    let name = format!("{plugin}.{}", description.name);
    let called = kernel.clone();
    table::kernel(name, &description.kwargs, move |inputs, kwargs| {
        Ok(called.call(inputs, kwargs)?)
    })
}
