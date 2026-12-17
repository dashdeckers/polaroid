//! The methods offered at a place.

use polaroid_builtins::Methods;
use polaroid_chain::fits;

#[test]
fn the_methods_called_on_an_expression_are_offered_the_most_picked_first_and_its_own_before_a_namespaces()
 {
    let methods = Methods::default();
    let offered: Vec<String> = fits(&methods, true)
        .into_iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        offered[..4],
        [
            "alias",
            "abs",
            "add",
            "agg_groups"
        ]
    );
    // its own come by name, and then each namespace with its methods by name
    let first = offered
        .iter()
        .position(|name| name.contains('.'))
        .ok_or("no namespace is offered");
    assert_eq!(first.map(|first| offered[first].as_str()), Ok("arr.agg"));
    assert!(offered[1..].is_sorted_by_key(|name| (name.contains('.'), name)));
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
