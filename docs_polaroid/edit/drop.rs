//! Drops: what is carried and where it is let go, as the one edit that makes, or none.

use polaroid_core::names::Kind;
use polaroid_edit::{Around, Carried, Onto, Place, Slot, apply, dropped};
use serde_json::{Value, json};

use super::{Result, document, in_node};

/// Returns a file with a number that was typed, a list of two expressions, a hole, and names.
pub(crate) fn file() -> Value {
    let long = json!({ "$expr": "is_long" });
    json!({
        "nodes": [
            { "id": "a", "block": "limit", "args": { "n": 5 } },
            { "id": "f", "block": "filter", "args": { "predicates": [long, { "Column": "n" }] } },
            { "id": "h", "block": "limit", "args": { "n": { "$arg": "n" } }, "with": { "n": 3 } },
        ],
        "expressions": {
            "is_long": { "Column": "a" },
            "rate": { "Column": { "$arg": "by" } },
        },
        "values": { "far": 7 },
        "ui": { "chips": { "far": { "x": 10, "y": 20 } } },
    })
}

/// Returns a slot at `place` that takes `takes`, with room beside it for a chip or with none.
fn slot(
    place: Place,
    takes: Kind,
    beside: Option<(i64, i64)>,
) -> Onto {
    Onto::Slot(Slot {
        place,
        takes,
        beside,
    })
}

/// Returns what `name` is as a thing carried.
pub(crate) fn name(name: &str) -> Carried {
    Carried::Name(name.into())
}

/// Returns `file()` after what is `carried` was let go `onto`, or none where the drop goes back.
pub(crate) fn let_go(
    carried: &Carried,
    onto: &Onto,
    is_copy: bool,
) -> Result<Option<Value>> {
    let document = document(file())?;
    let around = Around::default();
    let Some(edit) = dropped(&document, &around, carried, onto, is_copy) else {
        return Ok(None);
    };
    let after = apply(&document, &around, &edit)?.document;
    Ok(Some(serde_json::to_value(after)?))
}

/// Returns `file()` after a drop that is made.
pub(crate) fn made(
    carried: &Carried,
    onto: &Onto,
    is_copy: bool,
) -> Result<Value> {
    Ok(let_go(carried, onto, is_copy)?.ok_or("the drop goes back")?)
}

#[test]
fn a_name_let_go_on_an_empty_slot_is_put_there_as_a_reference_and_nothing_comes_out() -> Result {
    let after = made(
        &name("far"),
        &slot(in_node(0, "/args/m"), Kind::Value, None),
        false,
    )?;
    assert_eq!(
        after["nodes"][0]["args"],
        json!({ "n": 5, "m": { "$value": "far" } })
    );
    assert_eq!(after["ui"], file()["ui"]);
    Ok(())
}

#[test]
fn a_name_let_go_on_a_name_takes_its_place() -> Result {
    let first = slot(in_node(1, "/args/predicates/0"), Kind::Expression, None);
    let after = made(&name("rate"), &first, false)?;
    assert_eq!(
        after["nodes"][1]["args"]["predicates"][0],
        json!({ "$expr": "rate" })
    );
    assert_eq!(after["expressions"], file()["expressions"]);
    Ok(())
}

#[test]
fn what_was_typed_in_a_slot_comes_out_beside_its_card_as_a_chip_without_a_name() -> Result {
    let typed = slot(in_node(0, "/args/n"), Kind::Value, Some((300, 0)));
    let after = made(&name("far"), &typed, false)?;
    assert_eq!(after["nodes"][0]["args"]["n"], json!({ "$value": "far" }));
    assert_eq!(after["values"]["value"], json!(5));
    assert_eq!(after["ui"]["unnamed"], json!(["value"]));
    assert_eq!(after["ui"]["chips"]["value"], json!({ "x": 300, "y": 0 }));
    Ok(())
}

#[test]
fn a_drop_on_what_was_typed_goes_back_where_there_is_no_room_beside_it() -> Result {
    let typed = slot(in_node(0, "/args/n"), Kind::Value, None);
    assert_eq!(let_go(&name("far"), &typed, false)?, None);
    Ok(())
}

#[test]
fn a_slot_that_holds_a_hole_takes_nothing() -> Result {
    let hole = slot(in_node(2, "/args/n"), Kind::Value, Some((300, 0)));
    assert_eq!(let_go(&name("far"), &hole, false)?, None);
    Ok(())
}

#[test]
fn an_expression_is_no_value_and_a_value_stands_where_an_expression_is_taken() -> Result {
    let value = slot(in_node(0, "/args/m"), Kind::Value, None);
    assert_eq!(let_go(&name("is_long"), &value, false)?, None);
    let expression = slot(in_node(1, "/args/other"), Kind::Expression, None);
    let after = made(&name("far"), &expression, false)?;
    assert_eq!(
        after["nodes"][1]["args"]["other"],
        json!({ "$value": "far" })
    );
    Ok(())
}

#[test]
fn a_name_lifted_out_of_a_slot_leaves_it_and_stands_where_it_is_let_go() -> Result {
    let lifted = Carried::Held(in_node(1, "/args/predicates/0"), Kind::Expression);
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

#[test]
fn what_was_typed_and_is_carried_to_a_slot_becomes_an_entry_with_no_name_that_both_name() -> Result
{
    let lifted = Carried::Held(in_node(0, "/args/n"), Kind::Value);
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
fn two_entries_that_one_drop_makes_have_a_name_each() -> Result {
    let lifted = Carried::Held(in_node(1, "/args/predicates/1"), Kind::Expression);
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
    let lifted = Carried::Held(in_node(1, "/args/predicates/1"), Kind::Expression);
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
    // a plain value is its literal where an expression is taken
    let literal = json!({ "Literal": { "Dyn": { "Int": 7 } } });
    assert_eq!(copied(&name("far"), Kind::Expression)?, literal);
    let lifted = Carried::Held(in_node(1, "/args/predicates/0"), Kind::Expression);
    assert_eq!(copied(&lifted, Kind::Expression)?, json!({ "Column": "a" }));
    // what holds a hole is not copied
    assert_eq!(let_go(&name("rate"), &empty(Kind::Expression), true)?, None);
    Ok(())
}
