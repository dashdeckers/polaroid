//! The methods of an expression: each kind of Polars' node read as a call, as Python writes it.

mod derive;
mod docs;
mod kernel;
mod rows;

use std::fmt::{self, Display, Formatter};

use polaroid_core::kernels::Takes;
use polaroid_core::names::{Kind, reference};
use polaroid_core::{Kernels, Pointer};
use serde_json::Value;

pub use self::docs::Doc;

/// A method of an expression: the node of a new call, and where its receiver and arguments are.
#[derive(Clone, Debug, PartialEq)]
pub struct Method {
    /// Its namespace, `list` of `.list.contains()` or a kernel's plugin, or empty for none.
    pub namespace: String,
    /// Its name as Python writes it: `contains`, `ge`, `and_`.
    pub name: String,
    /// The enum and variant of its node, `/Function/function/ListExpr/Contains`; none for a kernel.
    pub variant: Option<Pointer>,
    /// The expression it is called on; none for a method without one, as `pl.concat_list(..)`.
    pub receiver: Option<Pointer>,
    /// The expressions it takes.
    pub inputs: Vec<Arg>,
    /// Its other arguments: the parts of its node that are no expression.
    pub options: Vec<Arg>,
    /// The node at its defaults: a null receiver, null for each input of a kernel, and each
    /// variadic input empty.
    node: Value,
}

/// An argument of a method: its name, where it is in the node, and the schema of its value.
#[derive(Clone, Debug, PartialEq)]
pub struct Arg {
    pub name: String,
    pub at: Pointer,
    /// Its value is a list of any number of expressions.
    pub is_variadic: bool,
    /// It may be left out: the last of its list, or a kwarg its kernel does not require.
    pub is_optional: bool,
    /// The schema of its value; `$ref`s into `expr_defs()`, a kwarg's into the `$defs` it carries.
    pub schema: Value,
}

/// The methods of an expression: Polars' own in the order of their rows, then the kernels.
#[derive(Clone, Debug)]
pub struct Methods {
    methods: Vec<Method>,
}

impl Default for Methods {
    /// Makes the table of the built-in methods, and panics with every row that is a mistake.
    fn default() -> Methods {
        let mut methods = Vec::new();
        let mut mistakes = Vec::new();
        for row in rows::rows() {
            match row.finished() {
                Ok(method) => methods.push(method),
                Err(mistake) => mistakes.push(mistake),
            }
        }
        if !mistakes.is_empty() {
            panic!("rows of methods: {}", mistakes.join("; "));
        }
        Methods { methods }
    }
}

impl Methods {
    /// Makes the table of the built-in methods and of each kernel `kernels` has, but a refused one.
    pub fn new(kernels: &Kernels) -> Methods {
        let sound = kernels
            .list()
            .filter_map(|(name, takes)| Some((name, takes.ok()?)));
        Methods::with(sound)
    }

    /// Makes the table of the built-in methods and of a kernel for each name in `kernels`, with
    /// what it takes.
    pub fn with<'a>(kernels: impl IntoIterator<Item = (&'a str, &'a Takes)>) -> Methods {
        let mut table = Methods::default();
        let kernels = kernels
            .into_iter()
            .map(|(name, takes)| kernel::method(name, takes));
        table
            .methods
            .extend(kernels);
        table
    }

    /// Returns every method, in the order of their rows.
    pub fn all(&self) -> impl Iterator<Item = &Method> {
        self.methods.iter()
    }

    /// Returns the method `node` is a call of, or none for another reference, a name under a
    /// literal, or a node of no row.
    pub fn read(
        &self,
        node: &Value,
    ) -> Option<&Method> {
        self.all()
            .find(|method| method.reads(node))
            .filter(|_| reference(&node["Literal"]).is_none())
    }

    /// Returns the method `name` of `namespace`, with a receiver or without.
    pub fn find(
        &self,
        namespace: &str,
        name: &str,
        receiver: bool,
    ) -> Option<&Method> {
        self.all()
            .find(|method| {
                method.namespace == namespace
                    && method.name == name
                    && method
                        .receiver
                        .is_some()
                        == receiver
            })
    }
}

/// A method reads as it is picked: its name after its namespace, as Python writes it, and a
/// function after `pl` where it has none.
impl Display for Method {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> fmt::Result {
        let Method {
            namespace, name, ..
        } = self;
        match (&self.receiver, namespace.as_str()) {
            (Some(_), "") => write!(f, "{name}"),
            (None, "") => write!(f, "pl.{name}"),
            _ => write!(f, "{namespace}.{name}"),
        }
    }
}

impl Method {
    /// Returns the node of this method called on `receiver`, its arguments at their defaults.
    pub fn call(
        &self,
        receiver: Value,
    ) -> Value {
        let mut node = self.node.clone();
        let slot = self
            .receiver
            .as_ref()
            .and_then(|at| node.pointer_mut(at.as_str()));
        if let Some(slot) = slot {
            *slot = receiver;
        }
        node
    }

    /// Checks whether `node` is a call of this method, whatever its receiver and arguments.
    pub fn reads(
        &self,
        node: &Value,
    ) -> bool {
        match self.variant {
            Some(_) => self.fits(&self.node, node, &Pointer::from("")),
            None => reference(node).is_some_and(|called| {
                called.kind == Kind::Kernel && Some(called.name) == self.node["$kernel"].as_str()
            }),
        }
    }

    /// Checks whether `node` is `template` but at a slot; `at` is where both are in the node.
    fn fits(
        &self,
        template: &Value,
        node: &Value,
        at: &Pointer,
    ) -> bool {
        if self.is_slot(at) {
            return true;
        }
        match (template, node) {
            (Value::Object(template), Value::Object(node)) => {
                template.len() == node.len()
                    && template
                        .iter()
                        .all(|(key, value)| {
                            node.get(key)
                                .is_some_and(|other| self.fits(value, other, &at.join(key)))
                        })
            }
            (Value::Array(template), Value::Array(node)) => {
                let given = at.join(
                    &template
                        .len()
                        .to_string(),
                );
                let fills = node.len() == template.len()
                    || node.len() == template.len() + 1 && self.is_slot(&given);
                fills
                    && template
                        .iter()
                        .zip(node)
                        .enumerate()
                        .all(|(i, (value, other))| {
                            self.fits(value, other, &at.join(&i.to_string()))
                        })
            }
            _ => template == node,
        }
    }

    /// Checks whether `at` is where the receiver or an argument is.
    fn is_slot(
        &self,
        at: &Pointer,
    ) -> bool {
        self.receiver
            .as_ref()
            == Some(at)
            || self
                .inputs
                .iter()
                .chain(&self.options)
                .any(|arg| &arg.at == at)
    }
}
