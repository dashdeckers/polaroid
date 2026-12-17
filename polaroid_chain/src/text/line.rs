//! The arguments a call shows on its line.

use polaroid_builtins::{Arg, Method};
use serde_json::Value;

use super::literal::plain;
use super::part;

/// Returns the arguments a call shows on its line, each with whether it stands under its name
/// there, and whether the line leaves any out.
pub fn on_line<'a>(
    method: &'a Method,
    node: &Value,
    is_kept: impl Fn(&Arg) -> bool,
) -> (Vec<(&'a Arg, bool)>, bool) {
    let defaults = method.call(Value::Null);
    let is_set = |input: &Arg| {
        let value = node.pointer(input.at.as_str());
        let is_off = |value: &Value| value.is_null() || value != part(&defaults, &input.at);
        is_kept(input) || value.is_some_and(|value| input.is_variadic || is_off(value))
    };
    let shown = method
        .inputs
        .iter()
        .rposition(is_set)
        .map_or(0, |last| last + 1);
    // a method of no inputs shows its first option where that is plain
    let first = method
        .options
        .first()
        .filter(|_| {
            method
                .inputs
                .is_empty()
        })
        .filter(|option| !plain(part(node, &option.at)).starts_with(['{', '[']));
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
