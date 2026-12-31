//! An expression as a chain: what it starts from, then a line for each call.

use polaroid_builtins::{Method, Methods};
use polaroid_chain::{arguments, links, on_line, text, typed};
use polaroid_core::names::{self, Kind, taken};
use polaroid_core::schema::expr_defs;
use polaroid_core::{Document, Pointer};
use polaroid_form::Control;
use serde_json::{Value, json};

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
    /// Whether an expression is taken where it stands; else a function there works out a value.
    pub is_expr: bool,
}

/// A call of a chain.
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    /// What is called: the name of the method, or that of the function with its `@`.
    pub name: String,
    /// The method it is of; none for a function of the file, which is drawn as its pill.
    pub method: Option<Method>,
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
    /// Returns the expression `expr` as its lines, its calls read by `methods`,
    /// where an expression is taken if it `is_expr`.
    pub fn new(
        document: &Document,
        methods: &Methods,
        expr: &Value,
        is_expr: bool,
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
        let start = start.map(|at| {
            let line = text(methods, part(&at));
            let function = names::name(part(&at)).filter(|named| named.kind == Kind::Expression);
            // a function with holes is a call, and each of them an argument of it
            let call = function.and_then(|named| {
                let expr = json!({ "$ref": "#/$defs/Expr" });
                let holes = taken(
                    document,
                    expr_defs(),
                    &expr,
                    document
                        .expressions
                        .get(named.name)?,
                );
                let args = holes
                    .into_iter()
                    .map(|(hole, schema)| {
                        let given = named
                            .with
                            .and_then(|with| with.get(&hole))
                            .unwrap_or(&Value::Null);
                        Arg {
                            at: at
                                .join("with")
                                .join(&hole),
                            form: Form::under(document, methods, expr_defs(), &schema, given, true)
                                .told(&hole, None),
                            name: hole,
                            on_line: Some(true),
                        }
                    });
                let args: Vec<Arg> = args.collect();
                let name = named.to_string();
                let written = line
                    .strip_prefix(&format!("{name}("))
                    .and_then(|rest| rest.strip_suffix(')'));
                (!args.is_empty()).then(|| Call {
                    written: written
                        .unwrap_or_default()
                        .to_owned(),
                    name,
                    method: None,
                    says: None,
                    typed: None,
                    args,
                    leaves: false,
                    nth: 0,
                })
            });
            Line {
                text: line,
                call,
                is_expr: is_expr
                    || !at
                        .as_str()
                        .is_empty(),
                at,
            }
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
                        let form =
                            Form::under(document, methods, defs, &arg.schema, part(at), true);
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
                    is_expr: is_expr
                        || !link
                            .at
                            .as_str()
                            .is_empty(),
                    call: Some(Call {
                        name: method.name.clone(),
                        method: Some(method.clone()),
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

    /// Checks whether the line of what takes it has a sign that lays it out: it is one line, of
    /// a call that has arguments or of a name, on which a call is put.
    pub fn folds(&self) -> bool {
        match &self.lines[..] {
            [line] => line
                .call
                .as_ref()
                .map_or(line.text != "_", Call::folds),
            _ => false,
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
    /// The call of a function is laid out.
    pub fn is_plain(&self) -> bool {
        self.typed.is_some()
            || self
                .method
                .is_some()
                && self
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
