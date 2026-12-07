//! The methods offered at a place: those of a namespace on what stands there, or the functions.

use polaroid_builtins::{Method, Methods};

/// The methods picked most, which are offered first.
const FIRST: [&str; 3] = ["pl.col", "pl.lit", "alias"];

/// Returns the methods of `namespace` that are called on an expression, or the functions for none.
pub fn fits<'a>(
    methods: &'a Methods,
    namespace: Option<&str>,
) -> Vec<&'a Method> {
    let mut fits: Vec<&Method> = methods
        .all()
        .filter(|method| match (namespace, &method.receiver) {
            (Some(namespace), Some(_)) => method.namespace == namespace,
            (None, None) => true,
            _ => false,
        })
        .collect();
    fits.sort_by_cached_key(|method| {
        let label = label(method);
        (!FIRST.contains(&label.as_str()), label)
    });
    fits
}

/// Returns the namespaces of the methods called on an expression: its own, then each as met.
pub fn namespaces(methods: &Methods) -> Vec<&str> {
    let mut namespaces = vec![""];
    for method in methods
        .all()
        .filter(|method| {
            method
                .receiver
                .is_some()
        })
    {
        if !namespaces.contains(
            &method
                .namespace
                .as_str(),
        ) {
            namespaces.push(&method.namespace);
        }
    }
    namespaces
}

/// Returns what a method is picked by: its name, or the full name of a function.
pub fn label(method: &Method) -> String {
    match (
        &method.receiver,
        method
            .namespace
            .as_str(),
    ) {
        (Some(_), _) => method.name.clone(),
        (None, "") => format!("pl.{}", method.name),
        (None, namespace) => format!("{namespace}.{}", method.name),
    }
}

/// Returns what stands before the name a method is picked by: a dot and its namespace, or nothing.
pub fn before(method: &Method) -> String {
    match (
        &method.receiver,
        method
            .namespace
            .as_str(),
    ) {
        (None, _) => String::new(),
        (Some(_), "") => ".".to_owned(),
        (Some(_), namespace) => format!(".{namespace}."),
    }
}
