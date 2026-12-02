//! Names in args: the helpers and the shop that the tests of names share.

mod calls;
mod cast;
mod fill;
mod given;
mod holes;
mod literal;
mod reference;
mod refused;
mod resolve;
mod uses;
mod values;

use std::sync::LazyLock;

use polaroid_core::names::{Names, resolve};
use polaroid_core::schema::expr_defs;
use polaroid_core::{Document, Fault, Kernels, Node};
use polars::VERSION;
use polars::prelude::{Expr, Literal};
use serde_json::{Value, json};

/// Returns an expression as Polars writes it in JSON.
fn written(expr: Expr) -> Value {
    serde_json::to_value(expr).unwrap_or_default()
}

/// Returns a column, as Polars writes it.
fn col(name: &str) -> Value {
    written(polars::prelude::col(name))
}

/// Returns a literal, as Polars writes it.
fn lit(value: impl Literal) -> Value {
    written(polars::prelude::lit(value))
}

/// Returns `left` and `right` under an operator such as `Multiply`, `Plus` or `Lt`.
fn binary(
    left: Value,
    op: &str,
    right: Value,
) -> Value {
    json!({ "BinaryExpr": { "left": left, "op": op, "right": right } })
}

/// Returns an expression under another name.
fn alias(
    expr: Value,
    name: &str,
) -> Value {
    json!({ "Alias": [expr, name] })
}

/// Returns `x` rounded to `places`.
fn rounded(
    x: Value,
    places: Value,
) -> Value {
    json!({ "Function": {
        "input": [x],
        "function": { "Round": { "decimals": places, "mode": "HalfToEven" } },
    } })
}

/// Returns a reference to the expression `name`.
fn expr(name: &str) -> Value {
    json!({ "$expr": name })
}

/// Returns a call of the function `name` that gives its holes `given`.
fn call(
    name: &str,
    given: Value,
) -> Value {
    json!({ "$expr": name, "with": given })
}

/// Returns the hole `name`, or the part of it that the pointer `at` reads.
fn hole(
    name: &str,
    at: &str,
) -> Value {
    match at {
        "" => json!({ "$arg": name }),
        at => json!({ "$arg": name, "at": at }),
    }
}

/// Returns the names of a shop: its values, its expressions and its functions.
fn shop() -> Value {
    let with_tax = |rate: Value| binary(lit(1), "Plus", rate);
    let in_band = json!({ "Function": {
        "input": [hole("x", ""), { "Literal": hole("band", "/lo") }, { "Literal": hole("band", "/hi") }],
        "function": { "Boolean": { "IsBetween": { "closed": "Left" } } },
    } });
    let listed = json!({ "Agg": { "Implode": { "input": col("item"), "maintain_order": hole("kept", "") } } });
    let total = binary(
        json!({ "Column": hole("column", "") }),
        "Multiply",
        col("quantity"),
    );
    let cheap = json!({ "Literal": { "$value": "bands", "at": "/cheap/hi" } });
    json!({
        "values": {
            "bands": { "cheap": { "lo": 0, "hi": 10 }, "dear": { "lo": 10, "hi": 1000 }, "per/kg": 100 },
            "ladder": [{ "lo": 0, "hi": 10 }, { "lo": 10 }],
            "rates": { "DE": 0.19, "FR": 0.2 },
            "home": ["DE"],
            "discount": { "office": 0.0, "food": 0.05 },
            "top": 2,
            "label": "cost",
            "by_price": [col("price")],
            "shown": [expr("discounted"), { "$value": "by_price", "at": "/0" }],
            "most": { "$value": "top" },
            "mixed": [1, "a"],
            "column": col("price"),
        },
        "expressions": {
            "rate": lit(0.19),
            "word": lit("big"),
            "gross": alias(binary(col("price"), "Multiply", with_tax(expr("rate"))), "gross"),
            "net_total": binary(col("price"), "Multiply", col("quantity")),
            "gross_total": alias(binary(expr("net_total"), "Multiply", with_tax(expr("rate"))), "gross_total"),
            "discounted": alias(binary(col("price"), "Multiply", col("rate")), "discounted"),
            "is_cheap": binary(col("price"), "Lt", cheap),
            "gross_of": binary(hole("x", ""), "Multiply", with_tax(hole("rate", ""))),
            "taxed": call("gross_of", json!({ "x": hole("x", ""), "rate": expr("rate") })),
            "in_band": in_band,
            "total_of": json!({ "Alias": [total, hole("name", "")] }),
            "twice": binary(hole("n", ""), "Multiply", lit(2)),
            "rounded": rounded(hole("x", ""), hole("places", "")),
            "listed": listed,
            "lifted": binary(hole("x", ""), "Plus", json!({ "Literal": hole("y", "") })),
        },
    })
}

/// Returns a document of no node that has the `expressions` and the `values` of `named`.
fn document(named: Value) -> Document {
    let names = |key: &str| {
        named[key]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(name, value)| (name.as_str().into(), value.clone()))
            .collect()
    };
    Document {
        polars: VERSION.to_owned(),
        directory: "out".into(),
        nodes: Vec::new(),
        keep: Vec::new(),
        expressions: names("expressions"),
        values: names("values"),
        groups: Default::default(),
        ui: Value::Null,
    }
}

/// Returns the node `out` of `block`, with `args` and what its `with` gives.
fn node(
    block: &str,
    args: Value,
    with: Value,
) -> Node {
    Node {
        id: "out".into(),
        block: block.to_owned(),
        inputs: Vec::new(),
        args,
        with: with
            .as_object()
            .cloned()
            .unwrap_or_default(),
        enabled: Value::Bool(true),
        ui: Value::Null,
    }
}

/// Returns a node that keeps the first `n` rows.
fn first(n: Value) -> Node {
    node("limit", json!({ "n": n }), json!({}))
}

/// Returns the schema of the args of a few blocks, as a registry would.
fn args_of(block: &str) -> Value {
    let exprs = json!({ "type": "array", "items": { "$ref": "#/$defs/Expr" } });
    let properties = match block {
        "limit" => json!({ "n": { "type": "integer", "minimum": 0 } }),
        "with_columns" | "select" => json!({ "exprs": exprs }),
        "filter" => json!({ "predicates": exprs }),
        "top_k" => json!({ "k": { "type": "integer" }, "by": exprs }),
        "label" => json!({
            "title": { "type": "string" },
            "shown": { "type": "boolean" },
            "ratio": { "type": ["number", "null"] },
            "share": { "type": "number" },
        }),
        "paint" => json!({
            "colours": { "type": "object", "additionalProperties": { "type": "string" } },
        }),
        _ => json!({}),
    };
    json!({ "type": "object", "properties": properties })
}

/// Returns what names resolve against in `document`, with no kernels.
fn plain(document: &Document) -> Names<'_> {
    static NONE: LazyLock<Kernels> = LazyLock::new(Kernels::default);
    Names {
        document,
        kernels: &NONE,
    }
}

/// Returns the args of `node` with every name of `document` resolved, as its block takes them.
fn resolved(
    document: &Document,
    node: &Node,
) -> Result<Value, Fault> {
    resolve(
        plain(document),
        &node.id,
        node,
        &args_of(&node.block),
        expr_defs(),
        None,
    )
}

/// Returns the reason of a fault, or nothing where there is none.
fn why<T>(result: Result<T, Fault>) -> String {
    result
        .err()
        .map(|fault| fault.why)
        .unwrap_or_default()
}
