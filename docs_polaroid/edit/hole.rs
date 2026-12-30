//! Holes that a drop makes on the rail of a card and puts back, and parts of a value.

use polaroid_core::names::Kind;
use polaroid_edit::{Around, Carried, List, Onto, Place, Spot, apply, dropped};
use serde_json::{Value, json};

use super::drop::{file, let_go, made, slot};
use super::questions::in_group;
use super::{Result, document, in_file, in_node};

/// Returns the rail of the card of the node that stands at `at` in the file.
fn rail(at: usize) -> Onto {
    Onto::Rail(Spot {
        list: List::File,
        at,
    })
}

#[test]
fn what_a_field_holds_let_go_on_the_rail_of_its_card_becomes_a_hole_the_node_gives_it() -> Result {
    let typed = Carried::Held(in_node(0, "/args/n"), Kind::Value, "n".into());
    let after = made(&typed, &rail(0), false)?;
    assert_eq!(after["nodes"][0]["args"]["n"], json!({ "$arg": "n" }));
    assert_eq!(after["nodes"][0]["with"], json!({ "n": 5 }));
    // the rail of another card takes it not, and a hole is no hole of a hole
    assert_eq!(let_go(&typed, &rail(1), false)?, None);
    let hole = Carried::Held(in_node(2, "/args/n"), Kind::Value, "n".into());
    assert_eq!(let_go(&hole, &rail(2), false)?, None);
    Ok(())
}

#[test]
fn a_hole_is_named_after_what_its_field_named_or_after_the_field() -> Result {
    let named = Carried::Held(
        in_node(1, "/args/predicates/0"),
        Kind::Expression,
        "predicates".into(),
    );
    let after = made(&named, &rail(1), false)?;
    let long = json!({ "$expr": "is_long" });
    assert_eq!(
        after["nodes"][1]["args"]["predicates"][0],
        json!({ "$arg": "is_long" })
    );
    assert_eq!(after["nodes"][1]["with"], json!({ "is_long": long }));
    // an item of a list has no name of its own, so its list names the hole
    let typed = Carried::Held(
        in_node(1, "/args/predicates/1"),
        Kind::Expression,
        "predicates".into(),
    );
    let after = made(&typed, &rail(1), false)?;
    assert_eq!(
        after["nodes"][1]["with"],
        json!({ "predicates": { "Column": "n" } })
    );
    Ok(())
}

#[test]
fn what_a_socket_holds_let_go_where_its_hole_stands_is_put_back_and_the_hole_is_gone() -> Result {
    let given = Carried::Held(in_node(2, "/with/n"), Kind::Value, "n".into());
    let stands = slot(in_node(2, "/args/n"), Kind::Value, None);
    let after = made(&given, &stands, false)?;
    assert_eq!(after["nodes"][2]["args"], json!({ "n": 3 }));
    assert_eq!(after["nodes"][2].get("with"), None);

    // so is the hole of a node that stands in a group
    let nodes = file()["nodes"].take();
    let grouped = document(json!({ "nodes": [], "groups": { "trim": { "nodes": nodes } } }))?;
    let given = Carried::Held(in_group("trim", 2, "/with/n"), Kind::Value, "n".into());
    let stands = slot(in_group("trim", 2, "/args/n"), Kind::Value, None);
    let edit = dropped(&grouped, &Around::default(), &given, &stands, false);
    let edit = edit.ok_or("the drop goes back")?;
    let after = apply(&grouped, &Around::default(), &edit)?.document;
    let node = &after.groups["trim"].nodes[2];
    assert_eq!(node.args, json!({ "n": 3 }));
    assert_eq!(json!(node.with), json!({}));
    Ok(())
}

#[test]
fn what_holds_a_hole_is_moved_within_what_has_it_alone_and_is_not_copied() -> Result {
    let hole = Carried::Held(in_node(2, "/args/n"), Kind::Value, "n".into());
    let other = |node| slot(in_node(node, "/args/m"), Kind::Value, None);
    let after = made(&hole, &other(2), false)?;
    assert_eq!(after["nodes"][2]["args"], json!({ "m": { "$arg": "n" } }));
    assert_eq!(after["nodes"][2]["with"], json!({ "n": 3 }));
    assert_eq!(let_go(&hole, &other(0), false)?, None);
    assert_eq!(let_go(&hole, &other(2), true)?, None);
    // what its node gives a hole is no part of its args
    let socket = slot(in_node(2, "/with/n"), Kind::Value, Some((300, 0)));
    assert_eq!(let_go(&hole, &socket, false)?, None);

    // the hole of a function is moved within its body, and into no other entry
    let hole = Carried::Held(
        in_file("/expressions/rate/Column"),
        Kind::Value,
        "Column".into(),
    );
    let inside = |entry: &str| {
        let at = format!("/expressions/{entry}/other");
        slot(in_file(&at), Kind::Value, None)
    };
    let after = made(&hole, &inside("rate"), false)?;
    assert_eq!(
        after["expressions"]["rate"],
        json!({ "other": { "$arg": "by" } })
    );
    assert_eq!(let_go(&hole, &inside("is_long"), false)?, None);

    // a hole that the group of the card gives is held to its side of the card as well
    let mut grouped = file();
    grouped["nodes"][2]["args"]["n"] = json!({ "$arg": "g" });
    grouped["nodes"][2]["with"] = json!({ "k": { "$arg": "g" } });
    let (grouped, around) = (document(grouped)?, Around::default());
    let given = Carried::Held(in_node(2, "/with/k"), Kind::Value, "k".into());
    let empty = slot(in_node(2, "/args/m"), Kind::Expression, None);
    assert_eq!(dropped(&grouped, &around, &given, &empty, false), None);
    let read = Carried::Held(in_node(2, "/args/n"), Kind::Value, "n".into());
    let empty = slot(in_node(2, "/with/j"), Kind::Value, None);
    assert_eq!(dropped(&grouped, &around, &read, &empty, false), None);

    // a name that hands a hole on is moved as the hole is, and its chip is not laid
    let mut handed = file();
    handed["nodes"][2]["args"]["n"] = json!({ "$expr": "rate", "with": { "by": { "$arg": "n" } } });
    let (document, around) = (document(handed)?, Around::default());
    let call = Carried::Held(in_node(2, "/args/n"), Kind::Expression, "n".into());
    let to = |node| slot(in_node(node, "/args/m"), Kind::Expression, None);
    let canvas = Onto::Canvas(List::File, (1, 2));
    assert!(dropped(&document, &around, &call, &to(2), false).is_some());
    assert_eq!(dropped(&document, &around, &call, &to(0), false), None);
    assert_eq!(dropped(&document, &around, &call, &canvas, false), None);
    Ok(())
}

/// Returns the file with an item typed around a hole of its node, and an expression typed around
/// a hole that a call of it gives.
fn holed() -> Value {
    let mut holed = file();
    holed["nodes"][0]["args"]["m"] = json!({ "$expr": "rate", "with": { "by": "n" } });
    holed["nodes"][1]["args"]["predicates"][1] = json!({ "Column": { "$arg": "least" } });
    holed["nodes"][1]["with"] = json!({ "least": "n" });
    holed["expressions"]["rate"] =
        json!({ "BinaryExpr": { "left": { "Column": { "$arg": "by" } }, "op": "Plus" } });
    holed
}

#[test]
fn what_was_typed_around_a_hole_makes_no_entry_of_its_own() -> Result {
    let (document, around) = (document(holed())?, Around::default());
    let item = Carried::Held(
        in_node(1, "/args/predicates/1"),
        Kind::Expression,
        "predicates".into(),
    );
    let piece = Carried::Held(
        in_file("/expressions/rate/BinaryExpr/left"),
        Kind::Expression,
        "left".into(),
    );
    let empty = slot(in_node(2, "/args/m"), Kind::Expression, None);
    for onto in [
        Onto::Canvas(List::File, (1, 2)),
        Onto::Sidebar,
        empty,
    ] {
        for is_copy in [false, true] {
            assert_eq!(dropped(&document, &around, &item, &onto, is_copy), None);
            assert_eq!(dropped(&document, &around, &piece, &onto, is_copy), None);
        }
    }
    // among the items of its list it moves as any item, and its node gives the hole as before
    let first = slot(in_node(1, "/args/predicates/0"), Kind::Expression, None);
    let moved = dropped(&document, &around, &item, &first, false).ok_or("it goes back")?;
    let after = serde_json::to_value(apply(&document, &around, &moved)?.document)?;
    assert_eq!(
        after["nodes"][1]["args"]["predicates"],
        json!([{ "Column": { "$arg": "least" } }, { "$expr": "is_long" }])
    );
    assert_eq!(after["nodes"][1]["with"], json!({ "least": "n" }));
    Ok(())
}

#[test]
fn what_was_typed_around_a_hole_is_moved_within_its_card_and_within_its_function() -> Result {
    let (document, around) = (document(holed())?, Around::default());
    let after = |from: Place, to: Place| -> Result<Value> {
        let carried = Carried::Held(from, Kind::Expression, "left".into());
        let onto = slot(to, Kind::Expression, None);
        let edit = dropped(&document, &around, &carried, &onto, false).ok_or("it goes back")?;
        Ok(serde_json::to_value(
            apply(&document, &around, &edit)?.document,
        )?)
    };
    let card = after(in_node(1, "/args/predicates/1"), in_node(1, "/args/m"))?;
    assert_eq!(
        card["nodes"][1]["args"],
        json!({ "predicates": [{ "$expr": "is_long" }], "m": { "Column": { "$arg": "least" } } })
    );
    assert_eq!(card["nodes"][1]["with"], json!({ "least": "n" }));
    assert_eq!(card["expressions"], holed()["expressions"]);
    // every call of the function gives the hole as before
    let body = "/expressions/rate/BinaryExpr";
    let function = after(
        in_file(&format!("{body}/left")),
        in_file(&format!("{body}/right")),
    )?;
    assert_eq!(
        function["expressions"]["rate"],
        json!({ "BinaryExpr": { "left": null, "op": "Plus", "right": { "Column": { "$arg": "by" } } } })
    );
    assert_eq!(function["nodes"], holed()["nodes"]);
    Ok(())
}

#[test]
fn a_value_typed_around_a_hole_goes_back_where_an_expression_is_taken() -> Result {
    let mut listed = file();
    listed["nodes"][2]["args"]["bounds"] = json!([1, { "$arg": "n" }]);
    let (document, around) = (document(listed)?, Around::default());
    let bounds = Carried::Held(in_node(2, "/args/bounds"), Kind::Value, "bounds".into());
    let onto = |takes| slot(in_node(2, "/args/m"), takes, None);
    let expression = onto(Kind::Expression);
    assert_eq!(
        dropped(&document, &around, &bounds, &expression, false),
        None
    );
    assert!(dropped(&document, &around, &bounds, &onto(Kind::Value), false).is_some());
    Ok(())
}

#[test]
fn a_part_of_a_value_is_named_where_it_lies_and_the_value_keeps_it() -> Result {
    let part = Carried::Held(in_file("/values/limits/most"), Kind::Value, "most".into());
    let after = made(
        &part,
        &slot(in_node(0, "/args/m"), Kind::Value, None),
        false,
    )?;
    let named = json!({ "$value": "limits", "at": "/most" });
    assert_eq!(after["nodes"][0]["args"]["m"], named);
    assert_eq!(after["values"]["limits"], json!({ "most": 9 }));
    assert_eq!(after.get("ui"), super::drop::file().get("ui"));
    // on the canvas it goes back
    assert_eq!(
        let_go(&part, &Onto::Canvas(List::File, (1, 2)), false)?,
        None
    );
    Ok(())
}

#[test]
fn a_piece_of_a_body_let_go_on_its_band_becomes_a_hole_that_every_use_is_given() -> Result {
    let piece = Carried::Held(
        in_file("/expressions/is_long/Column"),
        Kind::Value,
        "Column".into(),
    );
    let after = made(&piece, &Onto::Band("is_long".into()), false)?;
    assert_eq!(
        after["expressions"]["is_long"],
        json!({ "Column": { "$arg": "Column" } })
    );
    let call = json!({ "$expr": "is_long", "with": { "Column": "a" } });
    assert_eq!(after["nodes"][1]["args"]["predicates"][0], call);
    // the band of another expression takes it not
    assert_eq!(let_go(&piece, &Onto::Band("rate".into()), false)?, None);
    Ok(())
}

#[test]
fn what_every_call_gives_a_hole_goes_back_where_it_stands_and_what_they_give_differently_does_not()
-> Result {
    let mut called = file();
    called["nodes"][0]["enabled"] = json!({ "$expr": "is_long" });
    let (before, around) = (document(called)?, Around::default());
    let at = "/expressions/is_long/Column";
    let piece = Carried::Held(in_file(at), Kind::Value, "Column".into());
    let band = Onto::Band("is_long".into());
    let edit = dropped(&before, &around, &piece, &band, false).ok_or("a hole is made")?;
    let holed = apply(&before, &around, &edit)?.document;
    let given = Carried::Held(
        in_node(1, "/args/predicates/0/with/Column"),
        Kind::Value,
        "Column".into(),
    );
    let hole = slot(in_file(at), Kind::Value, None);
    let edit = dropped(&holed, &around, &given, &hole, false).ok_or("it goes back")?;
    assert_eq!(apply(&holed, &around, &edit)?.document, before);

    let calls = |one: &Value, other: &Value| {
        let mut holed = holed.clone();
        holed.nodes[0].enabled["with"]["Column"] = one.clone();
        holed.nodes[1].args["predicates"][0]["with"]["Column"] = other.clone();
        dropped(&holed, &around, &given, &hole, false)
    };
    assert!(calls(&json!("a"), &json!("a")).is_some());
    assert_eq!(calls(&json!("b"), &json!("a")), None);
    // what holds a hole is of what the call stands in, and stands for nothing in the body
    let open = json!({ "$arg": "by" });
    assert_eq!(calls(&open, &open), None);
    Ok(())
}
