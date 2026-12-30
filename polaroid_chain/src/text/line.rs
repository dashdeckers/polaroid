//! The arguments a call shows on its line.

use polaroid_builtins::{Arg, Method};
use serde_json::Value;

use super::part;

/// Returns the arguments a call shows on its line, each with whether it stands under its name
/// there, and whether the line leaves any out. The first option of a method of no inputs needs
/// no name where the line `draws` it.
pub fn on_line<'a>(
    method: &'a Method,
    node: &Value,
    is_kept: impl Fn(&Arg) -> bool,
    draws: impl Fn(&Arg) -> bool,
) -> (Vec<(&'a Arg, bool)>, bool) {
    let defaults = method.call(Value::Null);
    // an input that has to be given and is not is set too, so that the line says it is missing
    let is_set = |input: &Arg| match node.pointer(input.at.as_str()) {
        _ if is_kept(input) => true,
        Some(value) => input.is_variadic || value.is_null() || value != part(&defaults, &input.at),
        None => !input.is_optional,
    };
    let shown = method
        .inputs
        .iter()
        .rposition(is_set)
        .map_or(0, |last| last + 1);
    let first = method
        .options
        .first()
        .filter(|_| {
            method
                .inputs
                .is_empty()
        })
        .filter(|option| draws(option));
    // an option that is not at its default is named, so that the line says what is set, and
    // so is one that has to be given and is not
    let set = method
        .options
        .iter()
        .skip(usize::from(first.is_some()))
        .filter(|option| match node.pointer(option.at.as_str()) {
            Some(value) => value != part(&defaults, &option.at),
            None => !option.is_optional,
        });
    let args: Vec<(&Arg, bool)> = method
        .inputs
        .iter()
        .take(shown)
        .chain(first)
        .map(|arg| (arg, false))
        .chain(set.map(|option| (option, true)))
        .collect();
    let leaves = args.len() < method.inputs.len() + method.options.len();
    (args, leaves)
}
