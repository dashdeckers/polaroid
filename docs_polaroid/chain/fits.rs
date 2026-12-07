//! The methods offered at a place.

use polaroid_builtins::Methods;
use polaroid_chain::{before, fits, label, namespaces};

#[test]
fn the_methods_called_on_an_expression_are_offered_by_namespace_the_most_picked_first() {
    let methods = Methods::default();
    let spaces = [
        "", "name", "struct", "list", "arr", "str", "dt", "bin", "cat",
    ];
    assert_eq!(namespaces(&methods), spaces);
    let own: Vec<String> = fits(&methods, Some(""))
        .into_iter()
        .map(label)
        .collect();
    assert_eq!(
        own[..4],
        [
            "alias",
            "abs",
            "add",
            "agg_groups"
        ]
    );
    let text = fits(&methods, Some("str"));
    assert!(
        text.iter()
            .all(|method| method.namespace == "str"
                && method
                    .receiver
                    .is_some())
    );
    assert!(text.len() > 30);
    // every method that is called on an expression is offered in one namespace
    let offered: usize = spaces
        .iter()
        .map(|namespace| fits(&methods, Some(namespace)).len())
        .sum();
    let called = methods
        .all()
        .filter(|method| {
            method
                .receiver
                .is_some()
        })
        .count();
    assert_eq!(offered, called);
}

#[test]
fn where_nothing_stands_the_functions_are_offered_under_their_full_names() {
    let methods = Methods::default();
    let functions: Vec<String> = fits(&methods, None)
        .into_iter()
        .map(label)
        .collect();
    assert_eq!(
        functions[..4],
        [
            "pl.col",
            "pl.lit",
            "cs.all",
            "cs.by_dtype"
        ]
    );
    assert!(functions.contains(&"pl.when".to_owned()));
    assert!(!functions.contains(&"alias".to_owned()));
}

#[test]
fn a_method_stands_after_a_dot_and_its_namespace_and_a_function_after_nothing() -> crate::Result {
    let methods = Methods::default();
    let of = |namespace: &str, name: &str, receiver: bool| {
        methods
            .find(namespace, name, receiver)
            .map(before)
    };
    assert_eq!(of("", "gt", true).as_deref(), Some("."));
    assert_eq!(of("str", "len_chars", true).as_deref(), Some(".str."));
    assert_eq!(of("", "col", false).as_deref(), Some(""));
    Ok(())
}
