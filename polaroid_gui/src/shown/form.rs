//! The form of an open card: the fields of its node's args, by the schema of its block.

use std::collections::HashMap;

use polaroid_builtins::{Doc, Methods};
use polaroid_core::schema::expr_defs;
use polaroid_core::{Node, NodeId, Pointer, State};
use polaroid_form::{Control, Facts, Field, fields, nearest};
use serde_json::{Value, json};

use super::{Chain, Listed};
use crate::told::Told;

/// The form of a card: its lines, the args they are of, and where its fault is said.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Form {
    /// A line for each field, the args as a whole first.
    pub fields: Vec<Field>,
    pub args: Value,
    /// The line that what is wrong with the node is said on, where it is about an arg.
    pub faulted: Option<usize>,
    /// The chain of each field that holds an expression, by where the field is.
    pub chains: HashMap<Pointer, Chain>,
    /// The lines that are shown, each of a field or the head of a group of fields.
    pub lines: Vec<Listed>,
}

impl Form {
    /// Returns the form of `value` under `schema`, whose references lead into `defs`.
    pub fn under(
        methods: &Methods,
        defs: &Value,
        schema: &Value,
        value: &Value,
    ) -> Form {
        let fields = fields(defs, schema, value, &Facts::default());
        // a chain reads nothing, or a call: what is neither stays the JSON it is, and of the
        // references only the call of a kernel is read as one
        let chains = fields
            .iter()
            .filter_map(|field| {
                let held = value
                    .pointer(field.at.as_str())
                    .unwrap_or(&Value::Null);
                let is_read = || {
                    methods
                        .read(held)
                        .is_some()
                };
                let is_chain = match field.control.held() {
                    Control::Expression => held.is_null() || is_read(),
                    Control::Name => is_read(),
                    _ => false,
                };
                is_chain.then(|| (field.at.clone(), Chain::new(methods, held)))
            });
        Form {
            chains: chains.collect(),
            lines: fields
                .iter()
                .enumerate()
                .map(|(row, field)| Listed {
                    row,
                    depth: field
                        .at
                        .keys()
                        .count()
                        .saturating_sub(1),
                    ..Listed::default()
                })
                .collect(),
            fields,
            args: value.clone(),
            faulted: None,
        }
    }

    /// Returns the form with what `doc` says of each argument as the help of its field: of the
    /// argument `name` itself, and of each part of it that Python takes as an argument of its own.
    pub(super) fn told(
        mut self,
        name: &str,
        doc: Option<&Doc>,
    ) -> Form {
        for field in &mut self.fields {
            let key = field
                .at
                .keys()
                .last();
            let key = key
                .as_deref()
                .unwrap_or(name);
            // what Python says of an argument is said in place of what Rust says of its type
            if let Some(says) = doc.and_then(|doc| doc.arg(key)) {
                field.help = Some(says.to_owned());
            }
        }
        self
    }

    /// Returns the form of `value` under no schema, as a value of the file has none.
    pub(super) fn any(
        methods: &Methods,
        value: &Value,
    ) -> Form {
        Form::under(methods, &Value::Null, &Value::Bool(true), value)
    }

    /// Returns the form of the expression `expr`: its chain.
    pub(super) fn chained(
        methods: &Methods,
        expr: &Value,
    ) -> Form {
        Form::under(
            methods,
            expr_defs(),
            &json!({ "$ref": "#/$defs/Expr" }),
            expr,
        )
    }

    /// Returns the form of `node` by the schema of its block; none until its block is known.
    /// It is `kept`, the form made of that block before, where the args are still the same.
    pub(super) fn new(
        node: &Node,
        path: Option<&NodeId>,
        told: &Told,
        kept: Option<Form>,
    ) -> Form {
        let (known, check) = (told.known.as_ref(), told.check.as_ref());
        let offer = known.and_then(|known| {
            let offer = known
                .blocks
                .get(&node.block)?;
            Some((&known.defs, &offer.schema))
        });
        let Some((defs, schema)) = offer else {
            return Form::default();
        };
        let form = match kept.filter(|form| form.args == node.args) {
            Some(form) => form,
            None => Form::under(&told.methods, defs, schema, &node.args),
        };
        let found = check
            .zip(path)
            .and_then(|(check, path)| {
                check
                    .nodes
                    .get(path)
            });
        let fault = found.and_then(|found| match &found.state {
            State::Faulty(fault) | State::Incomplete(fault) => fault.at.as_ref(),
            State::Sound => None,
        });
        Form {
            // a fault said at the top is one about no arg that has a line
            faulted: fault
                .map(|at| nearest(&form.fields, at))
                .filter(|row| *row > 0),
            ..form
        }
    }
}
