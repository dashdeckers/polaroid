//! The methods offered at a place.

use polaroid_builtins::{Method, Methods};
use polaroid_chain::{fits, operator};

#[test]
fn the_methods_called_on_an_expression_are_offered_in_the_order_of_their_groups_and_then_by_name() {
    let methods = Methods::default();
    let offered: Vec<String> = fits(&methods, true)
        .into_iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(offered[0], "alias");
    let group = |name: &str| {
        name.split_once('.')
            .map(|(group, _)| group.to_owned())
    };
    for pair in offered[1..].windows(2) {
        let is_sorted = group(&pair[0]) != group(&pair[1]) || pair[0] < pair[1];
        assert!(is_sorted, "{pair:?}");
    }
    // a text is met more often than a category, and `len_chars` is a method of both
    let at = |name: &str| {
        offered
            .iter()
            .position(|offered| offered == name)
    };
    assert!(at("str.len_chars") < at("cat.len_chars"));
    // every method that is called on an expression is offered, and no function
    let called = methods
        .all()
        .filter(|method| {
            method
                .receiver
                .is_some()
        })
        .count();
    assert_eq!(offered.len(), called);
    assert!(offered.contains(&"str.len_chars".to_owned()));
    assert!(!offered.contains(&"pl.col".to_owned()));
}

#[test]
fn where_nothing_stands_the_functions_are_offered_under_their_full_names() {
    let methods = Methods::default();
    let functions: Vec<String> = fits(&methods, false)
        .into_iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(functions[..2], ["pl.col", "pl.lit",]);
    assert!(functions.contains(&"pl.when".to_owned()));
    assert!(!functions.contains(&"alias".to_owned()));
}

#[test]
fn an_operator_is_the_method_that_polars_says_it_is() {
    let methods = Methods::default();
    let offered: Vec<Method> = fits(&methods, true)
        .into_iter()
        .cloned()
        .collect();
    for (typed, name) in [
        (">", "gt"),
        (">=", "ge"),
        ("==", "eq"),
        ("+", "add"),
        (" / ", "truediv"),
        ("&", "and_"),
    ] {
        let method = operator(&offered, typed).map(ToString::to_string);
        assert_eq!(method.as_deref(), Some(name), "{typed}");
    }
    for typed in ["", "gt", "~", "> 1"] {
        assert!(operator(&offered, typed).is_none(), "{typed}");
    }
}
