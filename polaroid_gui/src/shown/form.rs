//! The form of an open card: the fields of its node's args, by the schema of its block.

use std::collections::HashMap;

use polaroid_builtins::{Doc, Methods};
use polaroid_core::schema::expr_defs;
use polaroid_core::{Document, Node, Pointer, names};
use polaroid_form::{Control, Field, fields, nearest};
use serde_json::{Value, json};

use super::{Chain, Given, Listed};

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

/// A field of a form with the form it is of: a place in the tree of what the form holds,
/// which is walked from the whole to the parts right under each.
#[derive(Clone, Copy, Debug)]
pub struct Part<'a> {
    pub form: &'a Form,
    pub field: &'a Field,
    row: usize,
}

impl<'a> Part<'a> {
    /// Returns the parts that lie right under it.
    pub fn parts(self) -> Vec<Part<'a>> {
        self.form
            .below(self.row)
            .into_iter()
            .filter_map(|row| self.form.part(row))
            .collect()
    }

    /// Returns the key it lies under in what holds it; nothing for the whole.
    pub fn key(self) -> String {
        self.field
            .at
            .keys()
            .last()
            .unwrap_or_default()
    }

    /// Returns what it is called: the last of its keys that is no number, else the whole's label.
    pub fn called(self) -> String {
        let is_name = |key: &String| {
            key.parse::<usize>()
                .is_err()
        };
        let named = self
            .field
            .at
            .keys()
            .filter(is_name)
            .last();
        let whole = &self.form.fields[0].label;
        named.unwrap_or_else(|| whole.clone())
    }

    /// Returns the control of what it holds.
    pub fn holds(self) -> &'a Control {
        self.field
            .control
            .held()
    }

    /// Returns its chain, where it holds an expression that is drawn as one.
    pub fn chain(self) -> Option<&'a Chain> {
        self.form
            .chains
            .get(&self.field.at)
    }

    /// Checks whether it is drawn on one line: a plain value, several of a few, what holds
    /// no kind yet, a plain chain, or a list, a tuple or a variant that holds only such.
    pub fn is_plain(self) -> bool {
        let chain = self.chain();
        match self.holds() {
            Control::Text(_)
            | Control::Number(_)
            | Control::Flag
            | Control::Choice(_)
            | Control::Ticks(_)
            | Control::Kind(..) => true,
            // a name is plain, and the call of a kernel is as plain as its chain
            Control::Name => chain.is_none_or(Chain::is_plain),
            Control::Expression => chain.is_some_and(Chain::is_plain),
            Control::List(_) | Control::Tuple | Control::Variant(_) => self
                .parts()
                .into_iter()
                .all(Part::is_plain),
            _ => false,
        }
    }
}

impl Form {
    /// Returns the field of `row` as a part of what the form holds.
    pub fn part(
        &self,
        row: usize,
    ) -> Option<Part<'_>> {
        let field = self
            .fields
            .get(row)?;
        Some(Part {
            form: self,
            field,
            row,
        })
    }

    /// Returns the field that `field` lies right under; the whole form lies under itself.
    pub fn above(
        &self,
        field: &Field,
    ) -> Option<&Field> {
        let above = field
            .at
            .as_str()
            .rsplit_once('/')
            .map_or("", |(above, _)| above);
        self.fields
            .iter()
            .find(|field| field.at.as_str() == above)
    }

    /// Checks whether `field` is taken out as an item of a list is: an item, or a list that is
    /// the whole form.
    pub fn is_item(
        &self,
        field: &Field,
    ) -> bool {
        self.above(field)
            .is_some_and(|above| matches!(above.control.held(), Control::List(_)))
    }

    /// Checks whether the line of `field` has a cross that takes out what it holds: that of an
    /// item of a list, and of what may be null.
    pub fn has_cross(
        &self,
        field: &Field,
    ) -> bool {
        field.may_be_null || self.is_item(field)
    }

    /// Returns the rows of the fields that lie right under the one of `row`.
    pub fn below(
        &self,
        row: usize,
    ) -> Vec<usize> {
        let above = self
            .fields
            .get(row)
            .map_or("", |field| field.at.as_str());
        let under = |field: &Field| {
            let at = field.at.as_str();
            at.strip_prefix(above)
                .filter(|rest| rest.starts_with('/'))
                .map(|rest| rest.rfind('/') == Some(0))
        };
        let below = self
            .fields
            .iter()
            .enumerate()
            .skip(row + 1);
        below
            .map_while(|(part, field)| Some((part, under(field)?)))
            .filter_map(|(part, is_right_under)| is_right_under.then_some(part))
            .collect()
    }

    /// Returns the form of `value` under `schema`, whose references lead into `defs`; a value that
    /// is not `is_in_file` is a default.
    pub fn under(
        document: &Document,
        methods: &Methods,
        defs: &Value,
        schema: &Value,
        value: &Value,
        is_in_file: bool,
    ) -> Form {
        let fields = fields(defs, schema, value, is_in_file);
        // an expression is a chain where empty, a call or a name; a name elsewhere only as a call
        let chains = fields
            .iter()
            .filter_map(|field| {
                let held = value
                    .pointer(field.at.as_str())
                    .unwrap_or(&Value::Null);
                let is_bare = match field.control.held() {
                    Control::Expression => held.is_null() || names::name(held).is_some(),
                    Control::Name => false,
                    _ => return None,
                };
                let chain = Chain::new(document, methods, held, field.is_expr);
                let is_chain = is_bare
                    || chain
                        .lines
                        .iter()
                        .any(|line| line.call.is_some());
                is_chain.then(|| (field.at.clone(), chain))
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

    /// Returns the form as that of the argument `name`, with what `doc` says of each argument as
    /// the help of its field: of `name` itself, and of each part of it that Python takes as an
    /// argument of its own.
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
        self.fields[0].label = name.to_owned();
        self
    }

    /// Returns the form of `value` under no schema, as a value of the file has none.
    pub(super) fn any(
        document: &Document,
        methods: &Methods,
        value: &Value,
    ) -> Form {
        Form::under(
            document,
            methods,
            &Value::Null,
            &Value::Bool(true),
            value,
            true,
        )
    }

    /// Returns the form of the expression `expr`: its chain.
    pub(super) fn chained(
        document: &Document,
        methods: &Methods,
        expr: &Value,
    ) -> Form {
        Form::under(
            document,
            methods,
            expr_defs(),
            &json!({ "$ref": "#/$defs/Expr" }),
            expr,
            true,
        )
    }

    /// Returns the form of `node` by the schema of its block; none until its block is known.
    /// It is `kept`, the form made of that block before, where the args are still the same,
    /// and what is wrong with the node is at `fault` under its args.
    pub(super) fn new(
        node: &Node,
        fault: Option<&Pointer>,
        given: &Given,
        kept: Option<Form>,
    ) -> Form {
        let Given { document, told, .. } = *given;
        let known = told.known.as_ref();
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
            None => Form::under(document, &told.methods, defs, schema, &node.args, true),
        };
        Form {
            // a fault said at the top is one about no arg that has a line
            faulted: fault
                .map(|at| nearest(&form.fields, at))
                .filter(|row| *row > 0),
            ..form
        }
    }
}
