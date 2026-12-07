//! An expression as a chain: what it starts from, then a line for each call.

use std::sync::LazyLock;

use polaroid_builtins::{Method, Methods};
use polaroid_chain::{arguments, links, on_line, text, typed};
use polaroid_core::Pointer;
use polaroid_core::schema::expr_defs;
use polaroid_form::Control;
use serde_json::Value;

use super::Form;

/// The methods of Polars' expressions, made once.
pub static METHODS: LazyLock<Methods> = LazyLock::new(Methods::default);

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
    pub method: &'static Method,
    /// What a person types for it where it is a plain literal.
    pub typed: Option<String>,
    /// Its arguments, the inputs first.
    pub args: Vec<Arg>,
    /// How many of its arguments its line shows, and whether that leaves any out.
    pub shown: usize,
    pub leaves: bool,
    /// Its arguments on its line as Python writes them.
    pub written: String,
}

/// An argument of a call.
#[derive(Clone, Debug, PartialEq)]
pub struct Arg {
    pub name: String,
    /// Where it is, under the expression.
    pub at: Pointer,
    pub form: Form,
}

impl Chain {
    /// Returns the expression `expr` as its lines.
    pub fn new(expr: &Value) -> Chain {
        let part = |at: &Pointer| {
            expr.pointer(at.as_str())
                .unwrap_or(&Value::Null)
        };
        let links = links(&METHODS, expr);
        // a chain of no call is what it holds, and one whose first call is called on something
        // that is no call starts from that
        let start = match links.first() {
            Some(first) => first
                .receiver
                .clone(),
            None => Some(Pointer::from("")),
        };
        let start = start.map(|at| Line {
            text: text(&METHODS, part(&at)),
            at,
            call: None,
        });
        let calls = links
            .iter()
            .map(|link| {
                let (method, node) = (link.method, part(&link.at));
                let (shown, leaves) = on_line(method, node, |_| false);
                let places = link
                    .inputs
                    .iter()
                    .chain(&link.options);
                let args = method
                    .inputs
                    .iter()
                    .chain(&method.options)
                    .zip(places)
                    .map(|(arg, at)| Arg {
                        name: arg.name.clone(),
                        at: at.clone(),
                        form: Form::under(expr_defs(), &arg.schema, part(at)),
                    });
                Line {
                    at: link.at.clone(),
                    text: text(&METHODS, node),
                    call: Some(Call {
                        method,
                        typed: typed(node),
                        args: args.collect(),
                        shown: shown.len(),
                        leaves,
                        written: arguments(&METHODS, method, node),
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
    /// Checks whether each argument its line shows is drawn on that line.
    pub fn is_plain(&self) -> bool {
        self.typed.is_some()
            || self
                .args
                .iter()
                .take(self.shown)
                .all(Arg::is_plain)
    }
}

impl Arg {
    /// Checks whether it is drawn on the line of its call: one plain field, or a plain chain.
    pub fn is_plain(&self) -> bool {
        let [field] = &self.form.fields[..] else {
            return false;
        };
        match field.control.held() {
            Control::Text(_) | Control::Number(_) | Control::Flag | Control::Choice(_) => true,
            Control::Name => true,
            Control::Expression => self
                .form
                .chains
                .get(&field.at)
                .is_some_and(Chain::is_plain),
            _ => false,
        }
    }
}
