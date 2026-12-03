//! An expression as its calls, each with where its node, its receiver and its arguments are.

use polaroid_builtins::{Method, Methods};
use polaroid_core::Pointer;
use serde_json::Value;

/// One call of a chain: its method, where its node is, and where what it takes is.
#[derive(Clone, Debug, PartialEq)]
pub struct Link<'a> {
    pub method: &'a Method,
    pub at: Pointer,
    /// Where the expression it is called on is; none for a method without one.
    pub receiver: Option<Pointer>,
    pub inputs: Vec<Pointer>,
    pub options: Vec<Pointer>,
}

/// Returns an expression as its calls, from what it starts from to its last call.
pub fn links<'a>(
    methods: &'a Methods,
    expr: &Value,
) -> Vec<Link<'a>> {
    let mut links = Vec::new();
    let mut next = Some(Pointer::from(""));
    while let Some(at) = next.take()
        && let Some(method) = expr
            .pointer(at.as_str())
            .and_then(|node| methods.read(node))
    {
        let under = |part: &Pointer| {
            part.keys()
                .fold(at.clone(), |at, key| at.join(&key))
        };
        let receiver = method
            .receiver
            .as_ref()
            .map(under);
        next = receiver.clone();
        links.push(Link {
            method,
            receiver,
            inputs: method
                .inputs
                .iter()
                .map(|arg| under(&arg.at))
                .collect(),
            options: method
                .options
                .iter()
                .map(|arg| under(&arg.at))
                .collect(),
            at,
        });
    }
    links.reverse();
    links
}
