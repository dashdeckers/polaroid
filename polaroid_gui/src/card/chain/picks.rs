//! The picks of a chain: what it starts from, the method of a call, and one to add.

use iced::{Element, Widget};
use polaroid_builtins::Method;
use polaroid_chain::{called, is_bare, literal_of, operator, rank, read, replaced, text};
use polaroid_core::Pointer;
use polaroid_core::names::Kind;
use polaroid_edit::{Edit, Place, written};
use polaroid_iced::{Narrow, typed_pick};
use serde_json::{Value, json};

use super::state::Chains;
use crate::card::{Looks, Message};

/// Returns a pick of the methods that are called on an expression, or of the functions where
/// not `is_called`, by their full names. It holds `held`, or shows a plus, and is typed in to
/// narrow what it offers. An operator is taken for its method.
fn methods<'a>(
    held: Option<&Method>,
    is_called: bool,
    looks: Looks<'a>,
    puts: impl Fn(&Method) -> Message + Clone + 'a,
) -> Narrow<'a, Method, Message> {
    let Chains { offers, .. } = looks.chain;
    let offered = match is_called {
        true => &offers.methods,
        false => &offers.functions,
    };
    let on_pick = puts.clone();
    typed_pick("+", held, offered, move |picked| on_pick(&picked)).reads(move |typed| {
        let method = operator(offered, typed)?;
        Some((method.to_string(), puts(method)))
    })
}

/// Returns the pick of what the chain at `place` starts from: a function under its full name, a
/// name of the file after its `@`, or a literal or a call as Python writes it.
pub fn start<'a>(
    place: Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let (document, methods) = (looks.document, looks.chain.methods);
    let functions = &looks
        .chain
        .offers
        .functions;
    // an entry does not name itself
    let own = place.entry();
    let names = document
        .expressions
        .keys()
        .chain(
            document
                .values
                .keys(),
        )
        .filter(|name| Some(name.as_str()) != own.as_deref())
        .map(|name| format!("@{name}"));
    let mut offered: Vec<_> = functions
        .iter()
        .map(Method::to_string)
        .chain(names)
        .collect();
    offered.sort_by_cached_key(|label| rank(label));
    let put = move |value| Message::Edit(Edit::Put(place.clone(), Some(value)));
    let puts = put.clone();
    let on_pick = move |label: String| {
        let Some(name) = label.strip_prefix('@') else {
            let function = functions
                .iter()
                .find(|function| function.to_string() == label);
            return puts(function.map_or(Value::Null, |function| function.call(Value::Null)));
        };
        let is_value = document
            .values
            .contains_key(name);
        let kind = [Kind::Expression, Kind::Value][usize::from(is_value)];
        // it is written as a name that is let go where an expression is taken
        puts(written(&json!({ kind.key(): name }), Kind::Expression))
    };
    typed_pick("pl.…", None, offered, on_pick)
        .reads(move |typed| {
            let literal = json!({ "Literal": literal_of(typed) });
            let is_literal = !typed.is_empty() && !is_bare(typed);
            let start = match is_literal {
                true => literal,
                false => read(&Value::Null, &Pointer::from(""), functions, typed)?,
            };
            Some((text(methods, &start), put(start)))
        })
        .boxed()
}

/// Returns the pick that holds the method of the call at `at` of the expression `expr` at
/// `place`, and puts another that is called the same way in its place.
pub fn other<'a>(
    method: &'a Method,
    expr: &'a Value,
    place: &Place,
    at: &Pointer,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let (place, at) = (place.clone(), at.clone());
    let table = looks.chain.methods;
    let is_called = method
        .receiver
        .is_some();
    methods(Some(method), is_called, looks, move |picked| {
        let replaced = replaced(table, expr, &at, picked);
        Message::Edit(Edit::Put(place.clone(), Some(replaced)))
    })
    .boxed()
}

/// Returns what calls a method on what stands at `at` of the expression `expr` at `place`: a
/// plus that is typed in to narrow the methods it offers, and calls the one picked.
pub fn add<'a>(
    expr: &'a Value,
    place: &Place,
    at: &Pointer,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let (place, at) = (place.clone(), at.clone());
    let offered = &looks
        .chain
        .offers
        .methods;
    let put = move |called| Message::Edit(Edit::Put(place.clone(), Some(called)));
    let (puts, on) = (put.clone(), at.clone());
    let add = methods(None, true, looks, move |method| {
        puts(called(expr, &on, method))
    })
    .reads(move |typed| Some((typed.to_owned(), put(read(expr, &at, offered, typed)?))));
    looks.help.of(
        add,
        "Calls a method on what stands before it: type to narrow those offered, and pick one.",
    )
}
