//! The kernel table of the core: each kernel of a loaded plugin, and why another is not loaded.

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
    let loaded = || {
        loads
            .iter()
            .flatten()
    };
    let unloaded = found
        .plugins
        .iter()
        .map(|plugin| Some((plugin.name(), "is found and not loaded")));
    let reasons = loads
        .iter()
        .filter_map(|load| load.as_ref().err())
        .map(reason)
        .chain(unloaded)
        .chain(
            found
                .refused
                .iter()
                .map(reason),
        )
        .flatten()
        .filter(|(name, _)| !loaded().any(|plugin| plugin.name() == *name))
        .map(|(name, why)| refused(name, format!("the plugin `{name}` {why}")));
    let bare = found
        .plugins
        .iter()
        .filter(|plugin| {
            plugin
                .library
                .is_none()
        })
        .map(|plugin| {
            let at = plugin
                .directory
                .display();
            refused(
                &plugin.name,
                format!("the plugin `{}` has no library in `{at}`", plugin.name),
            )
        });
    let called = loaded().flat_map(|plugin| {
        plugin
            .kernels()
            .iter()
            .map(|kernel| entry(plugin.name(), kernel))
    });
    Kernels::new(
        called
            .chain(bare)
            .chain(reasons),
    )
}

/// Returns the entry of `kernel` of the plugin `plugin`, whose call builds Polars' plugin call.
fn entry(
    plugin: &str,
    kernel: &Kernel,
) -> Entry {
    let description = kernel.description();
    let name = format!("{plugin}.{}", description.name);
    let takes: Vec<&str> = description
        .inputs
        .iter()
        .map(String::as_str)
        .collect();
    let called = kernel.clone();
    table::kernel(name, &takes, &description.kwargs, move |inputs, kwargs| {
        Ok(called.call(inputs, kwargs)?)
    })
}

/// Returns the plugin `refusal` is about and its reason, if it is about a plugin.
fn reason(refusal: &Refused) -> Option<(&str, &str)> {
    Some((
        refusal
            .plugin
            .as_deref()?,
        &refusal.reason,
    ))
}
