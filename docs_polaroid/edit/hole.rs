//! Holes that a drop makes on the rail of a card and puts back, and parts of a value.

use polaroid_core::names::Kind;
use polaroid_edit::{Carried, List, Onto, Spot};
use serde_json::json;

use super::drop::{let_go, made, slot};
use super::{Result, in_file, in_node};

/// Returns the rail of the card of the node that stands at `at` in the file.
fn rail(at: usize) -> Onto {
    Onto::Rail(Spot {
        list: List::File,
        at,
    })
}

#[test]
fn what_a_field_holds_let_go_on_the_rail_of_its_card_becomes_a_hole_the_node_gives_it() -> Result {
    let typed = Carried::Held(in_node(0, "/args/n"), Kind::Value);
    let after = made(&typed, &rail(0), false)?;
    assert_eq!(after["nodes"][0]["args"]["n"], json!({ "$arg": "n" }));
    assert_eq!(after["nodes"][0]["with"], json!({ "n": 5 }));
    // the rail of another card takes it not, and a hole is no hole of a hole
    assert_eq!(let_go(&typed, &rail(1), false)?, None);
    let hole = Carried::Held(in_node(2, "/args/n"), Kind::Value);
    assert_eq!(let_go(&hole, &rail(2), false)?, None);
    Ok(())
}

#[test]
fn a_hole_is_named_after_what_its_field_named_or_after_the_field() -> Result {
    let named = Carried::Held(in_node(1, "/args/predicates/0"), Kind::Expression);
    let after = made(&named, &rail(1), false)?;
    let long = json!({ "$expr": "is_long" });
    assert_eq!(
        after["nodes"][1]["args"]["predicates"][0],
        json!({ "$arg": "is_long" })
    );
    assert_eq!(after["nodes"][1]["with"], json!({ "is_long": long }));
    // an item of a list has no name of its own, so its list names the hole
    let typed = Carried::Held(in_node(1, "/args/predicates/1"), Kind::Expression);
    let after = made(&typed, &rail(1), false)?;
    assert_eq!(
        after["nodes"][1]["with"],
        json!({ "predicates": { "Column": "n" } })
    );
    Ok(())
}

#[test]
fn what_a_socket_holds_let_go_where_its_hole_stands_is_put_back_and_the_hole_is_gone() -> Result {
    let given = Carried::Held(in_node(2, "/with/n"), Kind::Value);
    let stands = slot(in_node(2, "/args/n"), Kind::Value, None);
    let after = made(&given, &stands, false)?;
    assert_eq!(after["nodes"][2]["args"], json!({ "n": 3 }));
    assert_eq!(after["nodes"][2].get("with"), None);
    Ok(())
}

#[test]
fn a_hole_is_moved_within_its_node_alone_and_is_not_copied() -> Result {
    let hole = Carried::Held(in_node(2, "/args/n"), Kind::Value);
    let other = |node| slot(in_node(node, "/args/m"), Kind::Value, None);
    let after = made(&hole, &other(2), false)?;
    assert_eq!(after["nodes"][2]["args"], json!({ "m": { "$arg": "n" } }));
    assert_eq!(after["nodes"][2]["with"], json!({ "n": 3 }));
    assert_eq!(let_go(&hole, &other(0), false)?, None);
    assert_eq!(let_go(&hole, &other(2), true)?, None);
    Ok(())
}

#[test]
fn a_part_of_a_value_is_named_where_it_lies_and_the_value_keeps_it() -> Result {
    let part = Carried::Held(in_file("/values/limits/most"), Kind::Value);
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
    let piece = Carried::Held(in_file("/expressions/is_long/Column"), Kind::Value);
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
