//! Drops of what a slot held, and copies: what the slot it came from is left with.

use polaroid_core::names::Kind;
use polaroid_edit::{Around, Carried, apply, dropped};
use serde_json::{Value, json};

use super::drop::{file, let_go, made, name, slot};
use super::{Result, document, in_node};

#[test]
fn a_name_lifted_out_of_a_slot_leaves_it_and_stands_where_it_is_let_go() -> Result {
    let lifted = Carried::Held(
        in_node(1, "/args/predicates/0"),
        Kind::Expression,
        "predicates".into(),
    );
    let after = made(
        &lifted,
        &slot(in_node(0, "/args/m"), Kind::Expression, None),
        false,
    )?;
    assert_eq!(
        after["nodes"][0]["args"]["m"],
        json!({ "$expr": "is_long" })
    );
    assert_eq!(
        after["nodes"][1]["args"]["predicates"],
        json!([{ "Column": "n" }])
    );
    Ok(())
}

/// Returns the node of a list of `items` after the first of them was let go on the slot that the
/// second one has inside.
fn first_into_second(items: Value) -> Result<Value> {
    let mut file = file();
    file["nodes"][1]["args"]["predicates"] = items;
    file["nodes"][1]["with"] = json!({ "h": 1, "k": 2 });
    let (document, around) = (document(file)?, Around::default());
    let first = Carried::Held(
        in_node(1, "/args/predicates/0"),
        Kind::Expression,
        "predicates".into(),
    );
    let inside = slot(
        in_node(1, "/args/predicates/1/Alias/0"),
        Kind::Expression,
        None,
    );
    let edit = dropped(&document, &around, &first, &inside, false).ok_or("it goes back")?;
    let after = serde_json::to_value(apply(&document, &around, &edit)?.document)?;
    Ok(after["nodes"][1].clone())
}

/// Returns what leaves its slot when it is carried: a name, a hole, and what was typed around one.
fn leaving() -> [Value; 3] {
    [
        json!({ "$expr": "is_long" }),
        json!({ "$arg": "h" }),
        json!({ "Column": { "$arg": "h" } }),
    ]
}

#[test]
fn what_leaves_a_list_for_a_slot_of_another_item_lands_in_that_item() -> Result {
    let last = json!({ "Alias": [{ "$arg": "k" }, "last"] });
    for first in leaving() {
        let second = json!({ "Alias": [{ "$expr": "rate" }, "second"] });
        let after = first_into_second(json!([first, second, last]))?;
        assert_eq!(
            after["args"]["predicates"],
            json!([{ "Alias": [first, "second"] }, last])
        );
        assert_eq!(after["with"], json!({ "h": 1, "k": 2 }));
    }
    Ok(())
}

#[test]
fn what_leaves_a_list_for_a_slot_of_its_last_item_lands_there_too() -> Result {
    for first in leaving() {
        let last = json!({ "Alias": [{ "$expr": "rate" }, "last"] });
        let after = first_into_second(json!([first, last]))?;
        assert_eq!(
            after["args"]["predicates"],
            json!([{ "Alias": [first, "last"] }])
        );
    }
    Ok(())
}

#[test]
fn what_leaves_a_call_leaves_its_place_there_empty() -> Result {
    let (column, name) = (json!({ "Column": "n" }), json!({ "$expr": "is_long" }));
    let clip = |least: &Value| {
        let bounds = json!({ "Clip": { "has_min": true, "has_max": true } });
        json!({ "Function": { "input": [column, least, { "$expr": "rate" }], "function": bounds } })
    };
    let named = |inner: &Value| json!({ "Alias": [inner, "m"] });
    let sum =
        |right: &Value| json!({ "BinaryExpr": { "left": column, "op": "Plus", "right": right } });
    // a socket is read by its name, so it goes with what it holds
    let rate = |with: Value| json!({ "$expr": "rate", "with": with });
    for (at, before, left) in [
        ("with/by", rate(json!({ "by": name })), rate(json!({}))),
        ("Function/input/1", clip(&name), clip(&Value::Null)),
        ("Alias/0", named(&name), named(&Value::Null)),
        ("BinaryExpr/right", sum(&name), sum(&Value::Null)),
    ] {
        let mut file = file();
        file["nodes"][1]["args"]["predicates"] = json!([before]);
        let (document, around) = (document(file)?, Around::default());
        let place = in_node(1, &format!("/args/predicates/0/{at}"));
        let lifted = Carried::Held(place, Kind::Expression, "input".into());
        let other = slot(in_node(0, "/args/m"), Kind::Expression, None);
        let edit = dropped(&document, &around, &lifted, &other, false).ok_or("it goes back")?;
        let after = serde_json::to_value(apply(&document, &around, &edit)?.document)?;
        assert_eq!(after["nodes"][0]["args"]["m"], name);
        assert_eq!(after["nodes"][1]["args"]["predicates"], json!([left]));
    }
    Ok(())
}

#[test]
fn what_was_typed_and_is_carried_to_a_slot_becomes_an_entry_with_no_name_that_both_name() -> Result
{
    let lifted = Carried::Held(in_node(0, "/args/n"), Kind::Value, "n".into());
    let after = made(
        &lifted,
        &slot(in_node(1, "/args/k"), Kind::Value, None),
        false,
    )?;
    let named = json!({ "$value": "value" });
    assert_eq!(after["values"]["value"], json!(5));
    assert_eq!(after["nodes"][0]["args"]["n"], named);
    assert_eq!(after["nodes"][1]["args"]["k"], named);
    assert_eq!(after["ui"]["unnamed"], json!(["value"]));
    // it lies nowhere: it is kept for as long as a slot names it
    assert_eq!(after["ui"]["chips"], file()["ui"]["chips"]);
    Ok(())
}

#[test]
fn an_item_of_a_list_let_go_on_another_item_of_it_moves_there_and_names_nothing() -> Result {
    let lifted = Carried::Held(
        in_node(1, "/args/predicates/1"),
        Kind::Expression,
        "predicates".into(),
    );
    let first = slot(
        in_node(1, "/args/predicates/0"),
        Kind::Expression,
        Some((300, 0)),
    );
    let after = made(&lifted, &first, false)?;
    assert_eq!(
        after["nodes"][1]["args"]["predicates"],
        json!([{ "Column": "n" }, { "$expr": "is_long" }])
    );
    assert_eq!(after["expressions"], file()["expressions"]);
    Ok(())
}

#[test]
fn two_entries_that_one_drop_makes_have_a_name_each() -> Result {
    let lifted = Carried::Held(
        in_node(1, "/args/predicates/1"),
        Kind::Expression,
        "predicates".into(),
    );
    let typed = slot(in_node(0, "/args/n"), Kind::Expression, Some((300, 0)));
    let after = made(&lifted, &typed, false)?;
    let expressions = &after["expressions"];
    assert_eq!(expressions["expression"], json!({ "Column": "n" }));
    assert_eq!(expressions["expression_2"], json!(5));
    assert_eq!(
        after["ui"]["unnamed"],
        json!(["expression", "expression_2"])
    );
    Ok(())
}

#[test]
fn nothing_is_let_go_where_it_came_from_nor_inside_or_around_it() -> Result {
    let lifted = Carried::Held(
        in_node(1, "/args/predicates/1"),
        Kind::Expression,
        "predicates".into(),
    );
    for near in [
        "/args/predicates/1",
        "/args/predicates",
        "/args/predicates/1/Column",
    ] {
        let near = slot(in_node(1, near), Kind::Expression, Some((300, 0)));
        assert_eq!(let_go(&lifted, &near, false)?, None);
    }
    Ok(())
}

#[test]
fn a_copy_is_what_was_carried_holds_and_leaves_where_it_came_from_as_it_was() -> Result {
    let empty = |takes| slot(in_node(0, "/args/m"), takes, None);
    let copied = |carried: &Carried, takes| -> Result<Value> {
        let after = made(carried, &empty(takes), true)?;
        assert_eq!(after["nodes"][1], file()["nodes"][1]);
        Ok(after["nodes"][0]["args"]["m"].clone())
    };
    assert_eq!(
        copied(&name("is_long"), Kind::Expression)?,
        json!({ "Column": "a" })
    );
    assert_eq!(copied(&name("far"), Kind::Value)?, json!(7));
    let literal = json!({ "Literal": { "Dyn": { "Int": 7 } } });
    assert_eq!(copied(&name("far"), Kind::Expression)?, literal);
    let lifted = Carried::Held(
        in_node(1, "/args/predicates/0"),
        Kind::Expression,
        "predicates".into(),
    );
    assert_eq!(copied(&lifted, Kind::Expression)?, json!({ "Column": "a" }));
    // what holds a hole is not copied
    assert_eq!(let_go(&name("rate"), &empty(Kind::Expression), true)?, None);
    Ok(())
}
