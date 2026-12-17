//! The picks of a chain: the method of a call, of one to add, and what a chain starts from.

use iced::{Element, Widget};
use polaroid_builtins::Method;
use polaroid_chain::{called, replaced};
use polaroid_core::Pointer;
use polaroid_core::names::Kind;
use polaroid_edit::{Edit, Place};
use polaroid_iced::{fitted_pick, typed_pick};
use serde_json::{Value, json};

use super::state::Chains;
use super::state::Message::Typed;
use crate::card::{Looks, Message};

/// Returns a pick of the methods that are called on an expression, or of the functions where
/// not `is_called`, by their full names. It holds `held`, or shows `placeholder`, and is typed
/// in to narrow what it offers.
pub fn methods<'a>(
    placeholder: &str,
    held: Option<&Method>,
    is_called: bool,
    looks: Looks<'a>,
    on_pick: impl Fn(&Method) -> Message + 'a,
) -> Element<'a, Message> {
    let Chains {
        state, offers, way, ..
    } = looks.chain;
    let offered = match is_called {
        true => &offers.methods,
        false => &offers.functions,
    };
    // what is typed is told from what is typed in every other pick by the way down to this one
    let typed = state
        .typing
        .as_ref()
        .filter(|(typing, _)| *typing == way)
        .map(|(_, typed)| typed.as_str());
    let on_typed = move |typed: Option<String>| {
        let typing = typed.map(|typed| (way, typed));
        Message::Chain(Typed(typing))
    };
    typed_pick(offered, placeholder, held, typed, on_typed, move |picked| {
        on_pick(&picked)
    })
    .boxed()
}

/// Returns a pick of the names of the file, which puts the one picked at `place`.
pub fn names<'a>(
    place: Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let document = looks.document;
    let offered = document
        .expressions
        .keys()
        .chain(
            document
                .values
                .keys(),
        )
        .map(|name| {
            name.as_str()
                .to_owned()
        })
        .collect();
    fitted_pick("@…", None, offered, move |name: String| {
        let kind = match document
            .values
            .contains_key(name.as_str())
        {
            true => Kind::Value,
            false => Kind::Expression,
        };
        Message::Edit(Edit::Put(place.clone(), Some(json!({ kind.key(): name }))))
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
    methods("", Some(method), is_called, looks, move |picked| {
        let replaced = replaced(table, expr, &at, picked);
        Message::Edit(Edit::Put(place.clone(), Some(replaced)))
    })
}

/// Returns what calls a method on the expression `expr` at `place`: a plus that is typed in to
/// narrow the methods it offers, and calls the one picked.
pub fn add<'a>(
    expr: &'a Value,
    place: &Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let place = place.clone();
    let add = methods("+", None, true, looks, move |method| {
        let called = called(expr, &Pointer::from(""), method);
        Message::Edit(Edit::Put(place.clone(), Some(called)))
    });
    looks.help.of(
        add,
        "Calls a method on the expression: type to narrow those offered, and pick one.",
    )
}
