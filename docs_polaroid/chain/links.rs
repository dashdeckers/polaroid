//! An expression as its calls.

use polaroid_builtins::Methods;
use polaroid_chain::links;
use polars::prelude::*;
use serde_json::json;

use crate::{Result, json_of, method};

#[test]
fn a_chain_is_its_calls_from_what_it_starts_from_to_its_last_each_with_its_places() -> Result {
    let methods = Methods::default();
    let found = col("s")
        .str()
        .contains(lit("x"), true)
        .not()
        .alias("found");
    let chain = json_of(found)?;
    let links = links(&methods, &chain);
    let calls: Vec<(String, &str)> = links
        .iter()
        .map(|link| {
            (
                link.method
                    .to_string(),
                link.at.as_str(),
            )
        })
        .collect();
    let contains = "/Alias/0/Function/input/0";
    let expected = [
        ("pl.col", "/Alias/0/Function/input/0/Function/input/0"),
        ("str.contains", contains),
        ("not_", "/Alias/0"),
        ("alias", ""),
    ];
    assert_eq!(calls, expected.map(|(label, at)| (label.to_owned(), at)));
    // each place is under the whole expression, so it is a place of the file as it is
    let link = &links[1];
    assert_eq!(
        link.receiver,
        Some(
            format!("{contains}/Function/input/0")
                .as_str()
                .into()
        )
    );
    assert_eq!(
        link.inputs,
        [
            format!("{contains}/Function/input/1")
                .as_str()
                .into()
        ]
    );
    let literal = format!("{contains}/Function/function/StringExpr/Contains/literal");
    assert_eq!(
        link.options.first(),
        Some(
            &literal
                .as_str()
                .into()
        )
    );
    assert_eq!(
        chain.pointer(link.inputs[0].as_str()),
        Some(&json_of(lit("x"))?)
    );
    assert_eq!(
        (
            &links[0].receiver,
            links[3]
                .options
                .len()
        ),
        (&None, 1)
    );
    Ok(())
}

#[test]
fn a_name_a_hole_or_nothing_that_a_chain_starts_from_is_no_call() -> Result {
    let methods = Methods::default();
    let sum = method(&methods, "", "sum")?.call(json!({ "$arg": "x" }));
    let links = links(&methods, &sum);
    assert_eq!(links.len(), 1);
    let start = links[0]
        .receiver
        .as_ref()
        .and_then(|at| sum.pointer(at.as_str()));
    assert_eq!(start, Some(&json!({ "$arg": "x" })));
    assert_eq!(self::links(&methods, &json!({ "$expr": "clean" })), []);
    assert_eq!(self::links(&methods, &json!(null)), []);
    Ok(())
}
