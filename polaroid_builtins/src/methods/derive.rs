//! A method made from its row: the real Rust call, made once on marked columns, read as JSON.

mod node;
mod payload;

use polaroid_core::Pointer;
use polaroid_core::schema::{expr_defs, field};
use polars::prelude::{Expr, PolarsResult};
use serde_json::Value;

use self::node::{Slots, marked};
use self::payload::{options, variant};
use super::{Arg, Method};

/// The methods whose nodes are the variants of the enum at `at`, under the namespace `name`.
pub(super) struct Namespace {
    pub(super) name: &'static str,
    pub(super) at: &'static str,
}

/// The way the payload of a node makes its method's options.
#[derive(Clone, Copy)]
pub(super) enum Payload {
    /// Its fields are the options; a node without a payload has none.
    Fields,
    /// Its fields but these, which tell two methods of one node apart.
    Except(&'static [&'static str]),
    /// It has no names of fields; these name it, or each part of a tuple.
    Named(&'static [&'static str]),
}

/// The result of a row's call: an expression, or Polars' refusal to build one.
pub(super) trait Built {
    /// Returns the expression, or Polars' error.
    fn built(self) -> PolarsResult<Expr>;
}

/// A row of the table: its method, or why it cannot be made.
pub(super) struct Row(Result<Method, String>);

impl Built for Expr {
    fn built(self) -> PolarsResult<Expr> {
        Ok(self)
    }
}

impl Built for PolarsResult<Expr> {
    fn built(self) -> PolarsResult<Expr> {
        self
    }
}

impl Namespace {
    /// Makes the method `name` of `call`, whose arguments other than `inputs` are the defaults.
    pub(super) fn method<const N: usize, B: Built>(
        &self,
        name: &'static str,
        inputs: [&'static str; N],
        payload: Payload,
        call: fn(Expr, [Expr; N]) -> B,
    ) -> Row {
        let made = marked(call)
            .and_then(|node| Slots::taken(node, &inputs))
            .and_then(|slots| {
                let (variant, content) = variant(&slots.node, self.at)
                    .ok_or_else(|| format!("the call makes no node at `{}`", self.at))?;
                let kind = format!("{}/{variant}", self.at);
                let options = options(&kind, content, payload, |at| slots.holds(at))
                    .ok_or("the payload is not what the row says")?;
                Ok(Method {
                    namespace: self.name.to_owned(),
                    name: name.to_owned(),
                    variant: Some(Pointer::from(kind.as_str())),
                    receiver: slots.receiver,
                    inputs: slots.inputs,
                    options,
                    node: slots.node,
                })
            });
        Row(made.map_err(|why| format!("`{}.{name}`: {why}", self.name)))
    }
}

impl Row {
    /// Returns the row as `change` leaves it, or its mistake `why` where `change` finds nothing.
    fn changed(
        self,
        why: &str,
        change: impl FnOnce(&mut Method) -> Option<()>,
    ) -> Row {
        Row(self
            .0
            .and_then(|mut method| match change(&mut method) {
                Some(()) => Ok(method),
                None => Err(format!("`{}.{}`: {why}", method.namespace, method.name)),
            }))
    }

    /// Gives each of `inputs` the default `value`, as Python's method has it.
    pub(super) fn with_default(
        self,
        inputs: &[&str],
        value: Expr,
    ) -> Row {
        let value = serde_json::to_value(&value).ok();
        self.changed(&format!("no input in {inputs:?}"), |method| {
            for name in inputs {
                let input = method
                    .inputs
                    .iter()
                    .find(|input| input.name == *name && !input.is_variadic)?;
                *method
                    .node
                    .pointer_mut(input.at.as_str())? = value.clone()?;
            }
            Some(())
        })
    }

    /// Makes options of `fields` of the struct around the enum, as the seed of `shuffle`.
    pub(super) fn beside(
        self,
        fields: &[&str],
    ) -> Row {
        self.changed(&format!("no {fields:?} beside its kind"), |method| {
            let kind = method
                .variant
                .as_ref()?
                .as_str();
            let holder = Pointer::from(
                kind.rsplitn(3, '/')
                    .last()?,
            );
            for name in fields {
                let at = holder.join(name);
                method
                    .node
                    .pointer(at.as_str())?;
                method
                    .options
                    .push(arg(name, at, false, false));
            }
            Some(())
        })
    }

    /// Returns the method with the schema of each argument, or why it is a mistake.
    pub(super) fn finished(self) -> Result<Method, String> {
        let mut method = self.0?;
        let defs = expr_defs();
        let name = format!("{}.{}", method.namespace, method.name);
        for arg in method
            .inputs
            .iter_mut()
            .chain(&mut method.options)
        {
            arg.schema = field(defs, &defs["Expr"], &arg.at)
                .cloned()
                .ok_or(format!("`{name}`: no schema at `{}`", arg.at.as_str()))?;
        }
        Ok(method)
    }
}

/// Returns an argument `name` at `at`, its schema still to be found.
pub(super) fn arg(
    name: &str,
    at: Pointer,
    is_variadic: bool,
    is_optional: bool,
) -> Arg {
    Arg {
        name: name.to_owned(),
        at,
        is_variadic,
        is_optional,
        schema: Value::Null,
    }
}
