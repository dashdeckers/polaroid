//! An expression on one line, as Python writes it.

mod line;
mod literal;

use polaroid_builtins::{Arg, Method, Methods};
use polaroid_core::Pointer;
use polaroid_core::names::{self, Reference};
use serde_json::Value;

pub use self::line::on_line;
pub use self::literal::{is_bare, literal_of, tag, typed};
use self::literal::{literal, plain};
use crate::links::links;

/// Returns an expression on one line as Python writes it, names as `@name`, holes as `$name`.
pub fn text(
    methods: &Methods,
    expr: &Value,
) -> String {
    let links = links(methods, expr);
    let start = match links.first() {
        Some(first) => first
            .receiver
            .as_ref(),
        None => Some(&Pointer::from("")),
    };
    let mut line = start.map_or(String::new(), |at| started(methods, part(expr, at)));
    for link in &links {
        let method = link.method;
        let root = match (
            &link.receiver,
            method
                .namespace
                .is_empty(),
        ) {
            (None, true) => "pl",
            _ => line.as_str(),
        };
        let path: Vec<&str> = [
            root,
            &method.namespace,
            &method.name,
        ]
        .into_iter()
        .filter(|name| !name.is_empty())
        .collect();
        let arguments = arguments(methods, method, part(expr, &link.at));
        line = format!("{}({arguments})", path.join("."));
    }
    line
}

/// Returns the value at `at` in `node`, or null.
pub(crate) fn part<'a>(
    node: &'a Value,
    at: &Pointer,
) -> &'a Value {
    node.pointer(at.as_str())
        .unwrap_or(&Value::Null)
}

/// Returns what a chain starts from where that is no call: a name, a hole, `_` for nothing.
fn started(
    methods: &Methods,
    node: &Value,
) -> String {
    match (names::name(node), node) {
        (Some(called), _) => named(methods, &called),
        (None, Value::Null) => "_".to_owned(),
        (None, Value::String(variant)) => format!("<{variant}>"),
        (None, _) => {
            let variant = node
                .as_object()
                .and_then(|tagged| tagged.keys().next());
            format!("<{}>", variant.map_or("?", String::as_str))
        }
    }
}

/// Returns a reference as text, a call with what it gives each hole: `@rate(by=pl.col("a"))`.
fn named(
    methods: &Methods,
    called: &Reference,
) -> String {
    let Some(with) = called.with else {
        return called.to_string();
    };
    let given = |value: &Value| {
        let is_expr = names::name(value).is_some() || literal(value).is_some();
        match is_expr
            || methods
                .read(value)
                .is_some()
        {
            true => expression(methods, value),
            false => plain(value),
        }
    };
    let filled: Vec<String> = with
        .iter()
        .map(|(hole, value)| format!("{hole}={}", given(value)))
        .collect();
    format!("{called}({})", filled.join(", "))
}

/// Returns the arguments a call shows on its line, and `…` where it leaves an option out.
pub fn arguments(
    methods: &Methods,
    method: &Method,
    node: &Value,
) -> String {
    if let Some(literal) = literal(node) {
        return literal;
    }
    // what is neither an object nor a list is a line
    let line = |value: &Value| Some(plain(value)).filter(|plain| !plain.starts_with(['{', '[']));
    let draws = |option: &Arg| line(part(node, &option.at)).is_some();
    let (shown, _) = on_line(method, node, |_| false, draws);
    let is_option = |arg| {
        method
            .options
            .iter()
            .any(|option| std::ptr::eq(option, arg))
    };
    let mut written = Vec::new();
    for &(arg, is_named) in &shown {
        let value = part(node, &arg.at);
        match (is_option(arg), value.as_array()) {
            // an option under its name is written where it is plain, and is three dots else
            (true, _) if is_named => {
                let held = line(value).unwrap_or_else(|| "…".to_owned());
                written.push(format!("{}={held}", arg.name));
            }
            (true, _) => written.push(plain(value)),
            (false, Some(items)) if arg.is_variadic => {
                written.extend(
                    items
                        .iter()
                        .map(|item| expression(methods, item)),
                );
            }
            (false, _) => written.push(expression(methods, value)),
        }
    }
    let options = shown
        .iter()
        .filter(|(arg, _)| is_option(*arg))
        .count();
    if options < method.options.len() {
        written.push("…".to_owned());
    }
    written.join(", ")
}

/// Returns an expression that is an argument: a literal as its bare value, else its chain.
fn expression(
    methods: &Methods,
    node: &Value,
) -> String {
    literal(node).unwrap_or_else(|| text(methods, node))
}
