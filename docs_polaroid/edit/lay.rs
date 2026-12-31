//! Drops on the canvas and on the sidebar: a chip laid, made without a name, or taken off.

use polaroid_core::names::Kind;
use polaroid_edit::{Around, Carried, Edit, List, Onto, apply, dropped};
use serde_json::json;

use super::drop::{file, let_go, made, name, slot};
use super::{Result, document, in_file, in_node};

#[test]
fn a_name_let_go_on_the_canvas_lays_its_chip_there_and_a_copy_is_a_new_chip_without_a_name()
-> Result {
    let canvas = Onto::Canvas(List::File, (40, 50));
    let after = made(&name("is_long"), &canvas, false)?;
    assert_eq!(after["ui"]["chips"]["is_long"], json!({ "x": 40, "y": 50 }));

    let after = made(&name("is_long"), &canvas, true)?;
    assert_eq!(after["expressions"]["expression"], json!({ "Column": "a" }));
    assert_eq!(
        after["ui"]["chips"]["expression"],
        json!({ "x": 40, "y": 50 })
    );
    assert_eq!(after["ui"]["unnamed"], json!(["expression"]));

    // the canvas of a group keeps its chips under the group
    let document = document(file())?;
    let group = Onto::Canvas(List::Group("trim".into()), (1, 2));
    let laid = dropped(&document, &Around::default(), &name("far"), &group, false);
    let place = in_file("/ui/groups/trim/chips/far");
    assert_eq!(
        laid,
        Some(Edit::Put(place, Some(json!({ "x": 1, "y": 2 }))))
    );
    Ok(())
}

#[test]
fn what_was_typed_and_is_let_go_on_the_canvas_becomes_a_chip_without_a_name_its_slot_names()
-> Result {
    let canvas = Onto::Canvas(List::File, (40, 50));
    let typed = Carried::Held(in_node(0, "/args/n"), Kind::Value, "n".into());
    let after = made(&typed, &canvas, false)?;
    assert_eq!(after["values"]["value"], json!(5));
    assert_eq!(after["nodes"][0]["args"]["n"], json!({ "$value": "value" }));
    assert_eq!(after["ui"]["chips"]["value"], json!({ "x": 40, "y": 50 }));

    // a name lifted out of a slot has its chip laid there, and the slot keeps it
    let named = Carried::Held(
        in_node(1, "/args/predicates/0"),
        Kind::Expression,
        "predicates".into(),
    );
    let after = made(&named, &canvas, false)?;
    assert_eq!(after["ui"]["chips"]["is_long"], json!({ "x": 40, "y": 50 }));
    assert_eq!(after["nodes"], file()["nodes"]);
    Ok(())
}

#[test]
fn a_chip_let_go_on_the_sidebar_is_taken_off_the_canvas_and_its_entry_stays() -> Result {
    let after = made(&name("far"), &Onto::Sidebar, false)?;
    assert_eq!(after["ui"]["chips"].get("far"), None);
    assert_eq!(after["values"], file()["values"]);
    // an entry that lies nowhere goes back
    assert_eq!(let_go(&name("is_long"), &Onto::Sidebar, false)?, None);
    Ok(())
}

#[test]
fn what_was_typed_and_is_let_go_on_the_sidebar_becomes_an_entry_of_ones_own_its_slot_names()
-> Result {
    let typed = Carried::Held(
        in_node(1, "/args/predicates/1"),
        Kind::Expression,
        "predicates".into(),
    );
    let after = made(&typed, &Onto::Sidebar, false)?;
    assert_eq!(after["expressions"]["expression"], json!({ "Column": "n" }));
    let slot = &after["nodes"][1]["args"]["predicates"][1];
    assert_eq!(slot, &json!({ "$expr": "expression" }));
    assert_eq!(
        (
            after["ui"].get("unnamed"),
            after["ui"]["chips"].get("expression")
        ),
        (None, None)
    );
    let after = made(&typed, &Onto::Sidebar, true)?;
    assert_eq!(after["expressions"]["expression"], json!({ "Column": "n" }));
    assert_eq!(after["nodes"], file()["nodes"]);

    // a name lifted out of a slot is listed there already, and a part of a value is no entry
    let named = Carried::Held(
        in_node(1, "/args/predicates/0"),
        Kind::Expression,
        "predicates".into(),
    );
    assert_eq!(let_go(&named, &Onto::Sidebar, false)?, None);
    let part = Carried::Held(in_file("/values/limits/most"), Kind::Value, "most".into());
    assert_eq!(let_go(&part, &Onto::Sidebar, false)?, None);
    Ok(())
}

#[test]
fn a_name_that_no_person_gave_lifted_out_of_a_slot_onto_the_sidebar_is_listed_from_then_on()
-> Result {
    let mut kept = file();
    kept["ui"]["unnamed"] = json!(["is_long"]);
    let (document, around) = (document(kept)?, Around::default());
    let named = Carried::Held(
        in_node(1, "/args/predicates/0"),
        Kind::Expression,
        "predicates".into(),
    );
    let edit = dropped(&document, &around, &named, &Onto::Sidebar, false);
    let after = apply(&document, &around, &edit.ok_or("the drop goes back")?)?.document;
    assert_eq!(
        after
            .ui
            .get("unnamed"),
        None
    );
    assert_eq!(after.nodes, document.nodes);
    Ok(())
}

#[test]
fn a_chip_without_a_name_let_go_on_the_sidebar_is_listed_under_the_name_it_was_kept_by() -> Result {
    let mut kept = file();
    kept["values"]["value"] = json!(2);
    kept["ui"] = json!({ "chips": { "value": { "x": 4, "y": 5 } }, "unnamed": ["value"] });
    let (document, around) = (document(kept)?, Around::default());
    let edit = dropped(&document, &around, &name("value"), &Onto::Sidebar, false);
    let after = apply(&document, &around, &edit.ok_or("the drop goes back")?)?.document;
    // it is no longer without a name, so it stays though nothing places or names it
    assert_eq!(after.values["value"], json!(2));
    let is_kept = |under: &str| {
        after.ui[under]
            .to_string()
            .contains("value")
    };
    assert!(!is_kept("unnamed") && !is_kept("chips"));
    Ok(())
}

#[test]
fn a_chip_without_a_name_let_go_on_the_slot_that_names_it_is_written_back_there() -> Result {
    let mut kept = file();
    kept["values"]["value"] = json!(2);
    kept["nodes"][0]["args"]["n"] = json!({ "$value": "value" });
    kept["nodes"][2]["with"]["n"] = json!({ "$value": "far" });
    kept["ui"] = json!({
        "chips": { "value": { "x": 4, "y": 5 }, "far": { "x": 10, "y": 20 } },
        "unnamed": ["value"],
    });
    let (document, around) = (document(kept)?, Around::default());
    let field = slot(in_node(0, "/args/n"), Kind::Value, None);
    let edit = dropped(&document, &around, &name("value"), &field, false);
    let after = apply(&document, &around, &edit.ok_or("the drop goes back")?)?.document;
    // the slot holds what was typed again, and the entry is gone as nothing names or places it
    assert_eq!(after.nodes[0].args["n"], json!(2));
    assert_eq!(
        after
            .values
            .get("value"),
        None
    );
    assert_eq!(after.ui["chips"].get("value"), None);

    // a name of a person's stays the name its slot names
    let socket = slot(in_node(2, "/with/n"), Kind::Value, None);
    let edit = dropped(&document, &around, &name("far"), &socket, false);
    let after = apply(&document, &around, &edit.ok_or("the drop is made")?)?.document;
    assert_eq!(after.nodes[2].with["n"], json!({ "$value": "far" }));
    assert_eq!(after.values["far"], json!(7));
    Ok(())
}

#[test]
fn the_list_of_entries_without_a_name_goes_with_the_last_of_them() -> Result {
    let mut kept = file();
    kept["values"]["value"] = json!(2);
    kept["nodes"][0]["args"]["n"] = json!({ "$value": "value" });
    kept["ui"] = json!({ "chips": { "value": { "x": 4, "y": 5 } }, "unnamed": ["value"] });
    let (document, around) = (document(kept)?, Around::default());
    // on the sidebar it is a person's own from then on, and in its slot it is typed again
    let field = slot(in_node(0, "/args/n"), Kind::Value, None);
    for onto in [Onto::Sidebar, field] {
        let edit = dropped(&document, &around, &name("value"), &onto, false);
        let after = apply(&document, &around, &edit.ok_or("the drop goes back")?)?.document;
        assert_eq!(
            after
                .ui
                .get("unnamed"),
            None
        );
    }
    Ok(())
}
