//! Drops: what is carried and where it is let go, as the one edit that makes, or none.

use polaroid_core::names::Kind;
use polaroid_edit::{Around, Carried, List, Onto, Place, Slot, Spot, apply, dropped};
use serde_json::{Value, json};

use super::{Result, document, in_file, in_node};

/// Returns a file with a number that was typed, a list of two expressions, a hole, a value
/// where an expression is taken, and names.
pub(crate) fn file() -> Value {
    let (long, far) = (json!({ "$expr": "is_long" }), json!({ "$value": "far" }));
    json!({
        "nodes": [
            { "id": "a", "block": "limit", "args": { "n": 5 } },
            { "id": "f", "block": "filter", "args": { "predicates": [long, { "Column": "n" }] } },
            { "id": "h", "block": "limit", "args": { "n": { "$arg": "n" } }, "with": { "n": 3 } },
            { "id": "v", "block": "filter", "args": { "predicates": [{ "Literal": far }] } },
        ],
        "expressions": {
            "is_long": { "Column": "a" },
            "rate": { "Column": { "$arg": "by" } },
        },
        "values": { "far": 7, "limits": { "most": 9 } },
        "ui": { "chips": { "far": { "x": 10, "y": 20 } } },
    })
}

/// Returns a slot at `place` that takes `takes`, with room beside it for a chip or with none.
pub(crate) fn slot(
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
fn the_default_of_a_group_takes_nothing() -> Result {
    let default = slot(in_file("/groups/trim/defaults/n"), Kind::Value, None);
    let held = Carried::Held(in_node(0, "/args/n"), Kind::Value, "n".into());
    for carried in [name("far"), held] {
        for is_copy in [false, true] {
            assert_eq!(let_go(&carried, &default, is_copy)?, None);
        }
    }
    Ok(())
}

#[test]
fn an_expression_is_no_value_and_a_value_stands_under_a_literal_where_an_expression_is_taken()
-> Result {
    let value = slot(in_node(0, "/args/m"), Kind::Value, None);
    assert_eq!(let_go(&name("is_long"), &value, false)?, None);
    let expression = slot(in_node(1, "/args/other"), Kind::Expression, None);
    let after = made(&name("far"), &expression, false)?;
    assert_eq!(
        after["nodes"][1]["args"]["other"],
        json!({ "Literal": { "$value": "far" } })
    );
    Ok(())
}

#[test]
fn a_value_under_a_literal_is_the_name_it_is_to_every_drop() -> Result {
    let held = in_node(3, "/args/predicates/0");
    let lifted = Carried::Held(held.clone(), Kind::Expression, "predicates".into());
    // where a value is taken it stands bare, and the slot it left holds nothing
    let value = slot(in_node(0, "/args/m"), Kind::Value, None);
    let after = made(&lifted, &value, false)?;
    assert_eq!(after["nodes"][0]["args"]["m"], json!({ "$value": "far" }));
    assert_eq!(after["nodes"][3]["args"]["predicates"], json!([]));
    // a name let go on it takes its place, and no entry is made of it
    let after = made(
        &name("is_long"),
        &slot(held, Kind::Expression, Some((300, 0))),
        false,
    )?;
    assert_eq!(
        after["nodes"][3]["args"]["predicates"],
        json!([{ "$expr": "is_long" }])
    );
    assert_eq!(after["expressions"], file()["expressions"]);
    // let go on the canvas it is the chip of its value, and the slot keeps it
    let after = made(&lifted, &Onto::Canvas(List::File, (5, 6)), false)?;
    assert_eq!(after["ui"]["chips"]["far"], json!({ "x": 5, "y": 6 }));
    assert_eq!(after["nodes"][3], file()["nodes"][3]);
    assert_eq!(after["values"], file()["values"]);
    Ok(())
}

#[test]
fn a_call_of_a_kernel_is_what_was_typed_to_every_drop() -> Result {
    let call = json!({ "$kernel": "kit.scale", "inputs": [{ "Column": "n" }] });
    let named = json!({ "$expr": "expression" });
    let mut called = file();
    called["nodes"][1]["args"]["predicates"][1] = call.clone();
    let (document, around) = (document(called)?, Around::default());
    let after = |carried: &Carried, onto: &Onto, is_copy: bool| -> Result<Value> {
        let edit = dropped(&document, &around, carried, onto, is_copy).ok_or("it goes back")?;
        let after = apply(&document, &around, &edit)?.document;
        Ok(serde_json::to_value(after)?)
    };
    let held = in_node(1, "/args/predicates/1");
    let lifted = Carried::Held(held.clone(), Kind::Expression, "predicates".into());
    // let go on the canvas it is a chip without a name, which its slot names
    let laid = after(&lifted, &Onto::Canvas(List::File, (1, 2)), false)?;
    assert_eq!(laid["expressions"]["expression"], call);
    assert_eq!(laid["nodes"][1]["args"]["predicates"][1], named);
    // carried to a slot it is an entry that both slots name, and a copy is the call once more
    let other = slot(in_node(0, "/args/m"), Kind::Expression, None);
    let both = after(&lifted, &other, false)?;
    assert_eq!(both["expressions"]["expression"], call);
    assert_eq!(both["nodes"][0]["args"]["m"], named);
    assert_eq!(both["nodes"][1]["args"]["predicates"][1], named);
    let copy = after(&lifted, &other, true)?;
    assert_eq!(copy["nodes"][0]["args"]["m"], call);
    assert_eq!(copy["expressions"], file()["expressions"]);
    // on the rail its hole is named after the field, and not after the kernel
    let rail = Onto::Rail(Spot {
        list: List::File,
        at: 1,
    });
    let given = after(&lifted, &rail, false)?;
    assert_eq!(given["nodes"][1]["with"], json!({ "predicates": call }));
    // a name let go on it pushes it out beside its card, and goes back where there is no room
    let beside = |at| slot(held.clone(), Kind::Expression, at);
    let pushed = after(&name("is_long"), &beside(Some((300, 0))), false)?;
    assert_eq!(pushed["expressions"]["expression"], call);
    assert_eq!(
        pushed["ui"]["chips"]["expression"],
        json!({ "x": 300, "y": 0 })
    );
    assert!(after(&name("is_long"), &beside(None), false).is_err());
    Ok(())
}

#[test]
fn an_entry_does_not_name_itself() -> Result {
    let inside = |of: &str| {
        let at = format!("/expressions/{of}/other");
        slot(in_file(&at), Kind::Expression, None)
    };
    assert_eq!(let_go(&name("is_long"), &inside("is_long"), false)?, None);
    let after = made(&name("is_long"), &inside("rate"), false)?;
    assert_eq!(
        after["expressions"]["rate"]["other"],
        json!({ "$expr": "is_long" })
    );
    Ok(())
}

#[test]
fn a_whole_entry_takes_a_drop_while_it_holds_nothing() -> Result {
    let mut emptied = file();
    emptied["expressions"]["empty"] = Value::Null;
    let (document, around) = (document(emptied)?, Around::default());
    let onto = |entry: &str| {
        let whole = slot(in_file(entry), Kind::Expression, Some((300, 0)));
        dropped(&document, &around, &name("is_long"), &whole, false)
    };
    let edit = onto("/expressions/empty").ok_or("the drop goes back")?;
    let after = apply(&document, &around, &edit)?.document;
    assert_eq!(after.expressions["empty"], json!({ "$expr": "is_long" }));
    assert_eq!(onto("/expressions/rate"), None);
    assert_eq!(onto("/expressions/is_long"), None);
    Ok(())
}

#[test]
fn a_name_let_go_on_the_line_of_another_takes_its_place_in_the_file() -> Result {
    let line = |name: &str| Onto::Line(name.into());
    let after = made(&name("far"), &line("limits"), false)?;
    let values = after["values"]
        .as_object()
        .ok_or("the file has values")?;
    assert_eq!(Vec::from_iter(values.keys()), ["limits", "far"]);
    for back in ["far", "rate"] {
        assert_eq!(let_go(&name("far"), &line(back), false)?, None, "{back}");
    }
    Ok(())
}
