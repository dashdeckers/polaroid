//! An expression as a chain: what it starts from, then a line for each call.

use polaroid_builtins::{Method, Methods};
use polaroid_chain::{arguments, links, on_line, text, typed};
use polaroid_core::Pointer;
use polaroid_core::schema::expr_defs;
use polaroid_form::Control;
use serde_json::Value;

use super::{Form, Part};

/// An expression as its view needs it: a line for what it starts from, and one for each call.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chain {
    pub lines: Vec<Line>,
}

/// One line of a chain.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// Where its node is, under the expression.
    pub at: Pointer,
    /// What it is as Python writes it; `_` for nothing.
    pub text: String,
    /// The call it is; none for what a chain starts from that is no call.
    pub call: Option<Call>,
}

/// A call of a chain.
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub method: Method,
    /// What Polars says of its method; none for a kernel.
    pub says: Option<&'static str>,
    /// What a person types for it where it is a plain literal.
    pub typed: Option<String>,
    /// Its arguments, the inputs first.
    pub args: Vec<Arg>,
    /// Whether its line leaves any of its arguments out.
    pub leaves: bool,
    /// Its arguments on its line as Python writes them.
    pub written: String,
    /// How many calls of the name of its method stand before it in its chain.
    pub nth: usize,
}

/// An argument of a call.
#[derive(Clone, Debug, PartialEq)]
pub struct Arg {
    pub name: String,
    /// Where it is, under the expression.
    pub at: Pointer,
    pub form: Form,
    /// Whether the line of its call shows it, and then whether under its name.
    pub on_line: Option<bool>,
}

impl Chain {
    /// Returns the expression `expr` as its lines, its calls read by `methods`.
    pub fn new(
        methods: &Methods,
        expr: &Value,
    ) -> Chain {
        let part = |at: &Pointer| {
            expr.pointer(at.as_str())
                .unwrap_or(&Value::Null)
        };
        let links = links(methods, expr);
        // a chain of no call is what it holds
        let start = match links.first() {
            Some(first) => first
                .receiver
                .clone(),
            None => Some(Pointer::from("")),
        };
        let start = start.map(|at| Line {
            text: text(methods, part(&at)),
            at,
            call: None,
        });
        let calls = links
            .iter()
            .enumerate()
            .map(|(at, link)| {
                let (method, node) = (link.method, part(&link.at));
                let doc = method.doc();
                let places = link
                    .inputs
                    .iter()
                    .chain(&link.options);
                let mut args: Vec<Arg> = method
                    .inputs
                    .iter()
                    .chain(&method.options)
                    .zip(places)
                    .map(|(arg, at)| {
                        // a kwarg of a kernel carries the definitions its schema refers to
                        let defs = arg
                            .schema
                            .get("$defs")
                            .unwrap_or(expr_defs());
                        let form = Form::under(methods, defs, &arg.schema, part(at));
                        Arg {
                            form: form.told(&arg.name, doc),
                            name: arg.name.clone(),
                            at: at.clone(),
                            on_line: None,
                        }
                    })
                    .collect();
                // a list without its name is its bare items, which only an input takes
                let draws = |option: &polaroid_builtins::Arg| {
                    args.iter()
                        .find(|arg| arg.name == option.name)
                        .and_then(|arg| arg.form.part(0))
                        .is_some_and(|whole| {
                            let is_list = matches!(whole.field.control, Control::List(_));
                            whole.is_plain() && !is_list
                        })
                };
                let (shown, leaves) = on_line(method, node, |_| false, draws);
                for arg in &mut args {
                    arg.on_line = shown
                        .iter()
                        .find(|(shown, _)| shown.name == arg.name)
                        .map(|&(_, is_named)| is_named);
                }
                Line {
                    at: link.at.clone(),
                    text: text(methods, node),
                    call: Some(Call {
                        method: method.clone(),
                        says: doc.map(|doc| doc.says),
                        typed: typed(node),
                        args,
                        leaves,
                        written: arguments(methods, method, node),
                        nth: links[..at]
                            .iter()
                            .filter(|before| before.method.name == method.name)
                            .count(),
                    }),
                }
            });
        Chain {
            lines: start
                .into_iter()
                .chain(calls)
                .collect(),
        }
    }

    /// Returns its call where it is one call and no more, which may stand on the line of what
    /// takes it.
    pub fn alone(&self) -> Option<&Call> {
        match &self.lines[..] {
            [line] => line.call.as_ref(),
            _ => None,
        }
    }

    /// Checks whether it is drawn on the line of what takes it: one line that is plain.
    pub fn is_plain(&self) -> bool {
        match &self.lines[..] {
            [line] => line
                .call
                .as_ref()
                .is_none_or(Call::is_plain),
            _ => false,
        }
    }
}

impl Call {
    /// Checks whether it has arguments to lay out: a plain literal and a call that takes
    /// nothing are their line.
    pub fn folds(&self) -> bool {
        self.typed.is_none() && !self.args.is_empty()
    }

    /// Checks whether each argument its line shows without its name is drawn on that line.
    pub fn is_plain(&self) -> bool {
        self.typed.is_some()
            || self
                .args
                .iter()
                .filter(|arg| arg.on_line == Some(false))
                .all(|arg| {
                    arg.form
                        .part(0)
                        .is_some_and(Part::is_plain)
                })
    }
}
