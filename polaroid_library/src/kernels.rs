//! The kernel table of the core: each kernel of a loaded plugin, and why another is not loaded.

use polaroid_core::Kernels;
use polaroid_core::kernels::{self as table, Entry};

use crate::kernel::Kernel;
use crate::plugin::{Plugin, Refused};
use crate::plugins::Load;

/// Returns the table of `plugins`: each kernel as `<plugin>.<kernel>`, else why it is not loaded.
pub fn kernels(
    plugins: &[(Plugin, Load)],
    refused: &[Refused],
) -> Kernels {
    let loaded = || {
        plugins
            .iter()
            .filter_map(|(_, load)| match load {
                Load::Loaded(loaded) => Some(loaded),
                _ => None,
            })
    };
    let reasons = plugins
        .iter()
        .filter_map(|(_, load)| load.refusal())
        .chain(refused)
        .filter_map(reason)
        .filter(|(name, _)| !loaded().any(|plugin| plugin.name() == *name))
        .map(|(name, why)| table::refused(name, format!("the plugin `{name}` {why}")));
    let bare = plugins
        .iter()
        .map(|(plugin, _)| plugin)
        .filter(|plugin| {
            plugin
                .library
                .is_none()
        })
        .map(|plugin| {
            let at = plugin
                .directory
                .display();
            table::refused(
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
