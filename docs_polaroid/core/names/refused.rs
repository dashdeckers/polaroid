//! Each row of the table "What is refused", with its reason, at the arg that has the name.

use polaroid_core::{Fault, Stage};
use serde_json::{Value, json};

use super::{binary, call, col, document, expr, hole, lit, node, resolved, rounded};

/// Returns the names of a shop, some of them wrong on purpose.
fn wrong() -> Value {
    json!({
        "expressions": {
            "gross": binary(col("price"), "Multiply", expr("net")),
            "net": binary(col("price"), "Minus", expr("gross")),
            "gross_of": binary(hole("x", ""), "Multiply", hole("rate", "")),
            "rounded": rounded(hole("x", ""), hole("places", "")),
            "half": binary(lit(3), "Multiply", lit(0.5)),
            "both": { "Alias": [hole("x", ""), hole("x", "")] },
        },
        "values": {
            "bands": { "cheap": { "lo": 0, "hi": 10 } },
            "ladder": [{ "lo": 0 }, { "lo": 10 }],
            "mixed": [1, "a"],
        },
    })
}

#[test]
fn each_row_of_the_table_is_refused_with_its_reason_at_its_arg() {
    let rows = [
        (expr("rate"), "no expression is called 'rate'"),
        (expr("gross"), "`gross` uses `net`, which uses `gross`"),
        (
            call("gross_of", json!({ "x": col("price") })),
            "`gross_of` takes `rate`, which is not given",
        ),
        (
            call(
                "gross_of",
                json!({ "x": col("price"), "rate": lit(1), "tax": 1 }),
            ),
            "`gross_of` takes no `tax`",
        ),
        (
            call("rounded", json!({ "x": col("price"), "places": "two" })),
            "`rounded`: `places` is the text \"two\", where a number is taken",
        ),
        (hole("x", ""), "`$x` is not given"),
        (
            call("both", json!({ "x": "price" })),
            "`$x` stands where an expression is taken, and where text",
        ),
        (
            json!({ "Literal": { "$value": "bands", "at": "/cheap/top" } }),
            "there is no `@bands.cheap.top`",
        ),
        (
            json!({ "Literal": { "$value": "ladder", "at": "/lo" } }),
            "`@ladder` is a list: name a row, as `@ladder[0]`",
        ),
        (
            json!({ "Literal": { "$value": "mixed" } }),
            "`@mixed` is no list of one kind, which a literal takes",
        ),
        (
            json!({ "$value": "bands", "at": 1 }),
            r#"{"$value":"bands","at":1} holds `$value`, and is no reference"#,
        ),
    ];
    let shop = document(wrong());
    let fault = |at: &str, why: &str| {
        Err(Fault {
            at: Some(at.into()),
            ..Fault::new(Stage::Args, why)
        })
    };
    for (expr, why) in rows {
        let out = node("select", json!({ "exprs": [expr] }), json!({}));
        assert_eq!(resolved(&shop, &out), fault("/exprs/0", why));
    }
    let half = node("limit", json!({ "n": expr("half") }), json!({}));
    let why = "`half` is no whole number, which `n` takes";
    assert_eq!(resolved(&shop, &half), fault("/n", why));
    // and the rows about a node's `with`
    let top = |with: Value| node("limit", json!({ "n": hole("s", "") }), with);
    let more = Err(Fault::new(Stage::Args, "`out` takes no `tax`"));
    assert_eq!(resolved(&shop, &top(json!({ "s": 1, "tax": 1 }))), more);
    let why = "`$s`: `$x` is a hole, and stands in no function or group";
    assert_eq!(
        resolved(&shop, &top(json!({ "s": hole("x", "") }))),
        fault("/n", why)
    );
    let gone = json!({ "s": { "$value": "gone" } });
    assert_eq!(
        resolved(&shop, &top(gone)),
        fault("/n", "`$s`: no value is called 'gone'")
    );
}
