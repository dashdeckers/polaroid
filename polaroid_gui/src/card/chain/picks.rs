//! The picks of a chain: the method of a call, and the namespace and method of one to add.

use std::fmt;

use iced::widget::{button, row, text};
use iced::{Center, Element, Widget};
use polaroid_builtins::Method;
use polaroid_chain::{called, fits, label, namespaces, replaced};
use polaroid_core::Pointer;
use polaroid_core::names::Kind;
use polaroid_edit::{Edit, Place};
use polaroid_iced::fitted_pick;
use polaroid_iced::theme::field::CODE;
use polaroid_iced::theme::{self, size, spacing};
use serde_json::{Value, json};

use super::code;
use super::state::Message::Narrow;
use crate::card::{Looks, Message};

/// A method as a pick offers it: by its name, or by the full name of a function.
#[derive(Clone, Copy, PartialEq)]
struct Offered<'a>(&'a Method);

/// A namespace as a pick offers it: by its name, and the methods of none as `base`.
#[derive(Clone, Copy, PartialEq)]
struct Space<'a>(&'a str);

impl fmt::Display for Offered<'_> {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        f.write_str(&label(self.0))
    }
}

impl fmt::Display for Space<'_> {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        f.write_str(match self.0 {
            "" => "base",
            namespace => namespace,
        })
    }
}

/// Returns a pick of the methods of `namespace`, the functions for none, that holds `held`.
pub fn methods<'a>(
    held: Option<&'a Method>,
    namespace: Option<&str>,
    looks: Looks<'a>,
    on_pick: impl Fn(&'a Method) -> Message + 'a,
) -> Element<'a, Message> {
    let offered = fits(looks.chain.methods, namespace)
        .into_iter()
        .map(Offered)
        .collect();
    let placeholder = match namespace {
        Some(_) => "method",
        None => "pl.…",
    };
    fitted_pick(
        placeholder,
        held.map(Offered),
        offered,
        move |Offered(picked)| on_pick(picked),
    )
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
    let namespace = method
        .receiver
        .as_ref()
        .map(|_| {
            method
                .namespace
                .as_str()
        });
    let (place, at) = (place.clone(), at.clone());
    let table = looks.chain.methods;
    methods(Some(method), namespace, looks, move |picked| {
        let replaced = replaced(table, expr, &at, picked);
        Message::Edit(Edit::Put(place.clone(), Some(replaced)))
    })
}

/// Returns what calls a method on the expression `expr` at `place`: a plus, and once that is
/// pressed the namespaces and the methods of the one picked.
pub fn add<'a>(
    expr: &'a Value,
    place: &Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let narrow = {
        let place = place.clone();
        move |namespace: &str| Message::Chain(Narrow(place.clone(), namespace.to_owned()))
    };
    let narrowed = looks
        .chain
        .state
        .adding
        .as_ref()
        .filter(|(of, _)| of == place)
        .and_then(|(_, picked)| {
            namespaces(looks.chain.methods)
                .into_iter()
                .find(|namespace| namespace == picked)
        });
    let Some(namespace) = narrowed else {
        let plus = button(text("+").size(size::NOTE))
            .padding(CODE)
            .style(theme::button::icon)
            .on_press(narrow(""));
        return looks.help.of(
            plus,
            "Calls a method on the expression: pick its namespace, then the method.",
        );
    };
    let spaces = namespaces(looks.chain.methods)
        .into_iter()
        .map(Space)
        .collect();
    let space = fitted_pick("", Some(Space(namespace)), spaces, move |Space(picked)| {
        narrow(picked)
    });
    let place = place.clone();
    let method = methods(None, Some(namespace), looks, move |method| {
        let called = called(expr, &Pointer::from(""), method);
        Message::Edit(Edit::Put(place.clone(), Some(called)))
    });
    row![
        space.boxed(),
        code("."),
        method
    ]
    .spacing(spacing::XXS)
    .align_y(Center)
    .boxed()
}
