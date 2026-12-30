//! The rail of a card, a hole made on it and put back, and a call with a socket for each hole.

use polaroid_gui::card::rail::MAKES;
use polaroid_gui::theme::tile::{GAP, PAD};
use polaroid_gui::{Command, Editor, Message};
use polaroid_iced::View;
use polaroid_iced::theme::{control, light, spacing};
use polars::prelude::{col, lit};
use serde_json::{Value, json};

use crate::carry::{args, carried, file, lifted};
use crate::chain::{cleared, numbered, seen};
use crate::chip::middle;
use crate::iced_tests::kit::{left, moved, shot, simulator};
use crate::{BAR, Result, after, answered, opened, press};

/// Returns what the node `id` of the file of `editor` gives its holes.
fn given(
    editor: &Editor,
    id: &str,
) -> Result<Value> {
    let node = editor
        .document()
        .nodes
        .iter()
        .find(|node| node.id.to_string() == id);
    Ok(json!(
        node.ok_or("the file has the node")?
            .with
    ))
}

/// Returns `file()` with its open card `few` as one of a group of two limits, which gives the
/// hole of the first; that of the second has a default.
fn grouped() -> Value {
    let holed = |id: &str, reads: &str, hole: &str| {
        let args = json!({ "n": { "$arg": hole } });
        let ui = json!({ "x": 20, "y": 20, "open": id == "second" });
        json!({ "id": id, "block": "limit", "inputs": [reads], "args": args, "ui": ui })
    };
    let mut carded = file();
    carded["groups"]["both"] = json!({ "defaults": { "m": 7 }, "nodes": [
        { "id": "in", "block": "input", "ui": { "x": 500, "y": 20 } },
        holed("first", "in/frame", "n"),
        holed("second", "first/frame", "m"),
        { "id": "out", "block": "output", "inputs": ["second/frame"], "ui": { "x": 500, "y": 200 } },
    ] });
    carded["nodes"][1]["block"] = json!("both");
    carded["nodes"][1]["args"] = json!({});
    carded["nodes"][1]["with"] = json!({ "n": 2 });
    // the chip of a value shows a seven of its own
    carded["ui"] = json!({});
    carded
}

#[test]
fn a_card_has_a_socket_for_each_hole_of_its_node_where_what_the_hole_is_given_is_typed() -> Result {
    let mut holed = file();
    holed["nodes"][1]["args"]["n"] = json!({ "$arg": "n" });
    holed["nodes"][1]["with"] = json!({ "n": 2, "gone": 1 });
    let (mut editor, _) = opened(holed)?;
    after(&mut editor, |simulator| {
        // the hole, and what is given and no hole reads
        simulator.find("$n")?;
        simulator.find("$gone")?;
        simulator.click("2")?;
        simulator.typewrite("1");
        Ok(())
    })?;
    assert!([json!(12), json!(21)].contains(&given(&editor, "few")?["n"]));
    shot(&mut simulator(editor.view()), &light(), "gui-rail")?;
    Ok(())
}

#[test]
fn a_socket_is_drawn_as_the_field_its_hole_stands_in() -> Result {
    let mut holed = file();
    let over = serde_json::to_value(col("n").gt(lit(1)))?;
    holed["nodes"][2]["args"]["predicates"] = json!([{ "$arg": "over" }]);
    holed["nodes"][2]["with"] = json!({ "over": over });
    let (editor, _) = opened(holed)?;
    let mut simulator = simulator(editor.view());
    simulator.find("gt")?;
    assert!(
        simulator
            .find(
                over.to_string()
                    .as_str()
            )
            .is_err()
    );
    Ok(())
}

#[test]
fn the_cross_of_a_socket_leaves_its_hole_open() -> Result {
    for held in [
        json!(2),
        json!({ "$value": "most" }),
    ] {
        let mut holed = file();
        holed["nodes"][1]["args"]["n"] = json!({ "$arg": "n" });
        holed["nodes"][1]["with"] = json!({ "n": held });
        let (mut editor, _) = opened(holed)?;
        let (_, line) = seen(&editor, "$n")?;
        let card = editor.shown().cards[1].bounds;
        let cross = card.x + card.width - PAD - spacing::L - control::S / 2.0;
        // the line of what is given has no cross of its own beside that of the socket
        let before = editor
            .document()
            .clone();
        press(&mut editor, &[(cross - control::S - GAP, line)]);
        assert_eq!(editor.document(), &before);
        press(&mut editor, &[(cross, line)]);
        assert_eq!(args(&editor, "few")?, json!({ "n": { "$arg": "n" } }));
        assert_eq!(given(&editor, "few")?, json!({}));
        seen(&editor, "$n")?;
    }
    Ok(())
}

#[test]
fn the_card_of_a_group_has_a_socket_for_each_hole_of_its_group_and_one_it_gives_nothing_shows_the_default()
-> Result {
    let (mut editor, _) = opened(grouped())?;
    assert_eq!(editor.shown().cards[1].wrong, None);
    after(&mut editor, |simulator| {
        simulator.find("$n")?;
        simulator.find("$m")?;
        simulator.click("7")?;
        simulator.typewrite("1");
        Ok(())
    })?;
    let typed = given(&editor, "few")?;
    assert_eq!(typed["n"], json!(2));
    assert!([json!(17), json!(71)].contains(&typed["m"]));
    assert_eq!(
        editor
            .document()
            .groups["both"]
            .defaults["m"],
        json!(7)
    );
    Ok(())
}

#[test]
fn a_part_typed_over_in_the_default_of_a_group_writes_that_default_whole() -> Result {
    let subset = json!({ "options": { "subset": { "$arg": "by" } } });
    let mut carded = file();
    carded["groups"]["once"] = json!({
        "defaults": { "by": [{ "Column": "one" }, { "Column": "two" }] },
        "nodes": [
            { "id": "in", "block": "input" },
            { "id": "first", "block": "unique", "inputs": ["in/frame"], "args": subset },
            { "id": "out", "block": "output", "inputs": ["first/frame"] },
        ],
    });
    carded["nodes"][1]["block"] = json!("once");
    carded["nodes"][1]["args"] = json!({});
    let (mut editor, _) = opened(carded)?;
    after(&mut editor, |simulator| {
        simulator.click("one")?;
        simulator.typewrite("s");
        Ok(())
    })?;
    let by = &given(&editor, "few")?["by"];
    assert_eq!(by[1], json!({ "Column": "two" }));
    assert_eq!(
        by[0]["Column"]
            .as_str()
            .map(str::len),
        Some(4)
    );
    Ok(())
}

#[test]
fn a_hole_that_a_node_in_a_group_of_the_file_leaves_open_is_the_groups_and_its_socket_holds_the_default()
-> Result {
    let mut file = grouped();
    file["nodes"][2] = json!({
        "id": "other",
        "block": "both",
        "inputs": ["sound/frame"],
        "with": { "n": 1, "m": 3 },
        "ui": { "x": 410, "y": 20 },
    });
    let (mut editor, mut worker) = opened(file)?;
    let head = editor.shown().cards[2]
        .bounds
        .center();
    let head = (head.x, head.y + BAR);
    press(&mut editor, &[head, head]);
    editor.update(Message::View(View::default()));
    let asks = after(&mut editor, |simulator| {
        simulator.click("7")?;
        simulator.typewrite("1");
        Ok(())
    })?;
    answered(&mut editor, &mut worker, asks);
    let both = &editor
        .document()
        .groups["both"];
    assert!([json!(17), json!(71)].contains(&both.defaults["m"]));
    assert_eq!(json!(both.nodes[2].with), json!({}));
    assert_eq!(given(&editor, "other")?, json!({ "n": 1, "m": 3 }));
    editor.update(Message::Command(Command::Leave));
    assert!(
        editor
            .shown()
            .cards
            .values()
            .all(|card| card.wrong.is_none())
    );
    Ok(())
}

#[test]
fn a_label_let_go_on_the_rail_of_its_card_makes_a_hole_and_its_socket_puts_it_back() -> Result {
    let (mut editor, _) = opened(file())?;
    let label = seen(&editor, "n")?;
    let column = simulator(editor.view())
        .find("2")?
        .bounds()
        .x
        + 6.0;
    lifted(&mut editor, label, (column, label.1))?;
    // the rail shows only now, to say what a drop on it makes
    let rail = seen(&editor, MAKES)?;
    after(&mut editor, |simulator| {
        moved(simulator, rail);
        simulator.simulate([left(false)]);
        Ok(())
    })?;
    assert_eq!(args(&editor, "few")?, json!({ "n": { "$arg": "n" } }));
    assert_eq!(given(&editor, "few")?, json!({ "n": 2 }));

    let (socket, label) = (seen(&editor, "$n")?, seen(&editor, "n")?);
    carried(&mut editor, socket, (column, label.1))?;
    assert_eq!(args(&editor, "few")?, json!({ "n": 2 }));
    assert_eq!(given(&editor, "few")?, json!({}));
    Ok(())
}

#[test]
fn what_says_that_a_carry_would_make_a_hole_lies_over_the_lines_of_its_card_and_moves_none()
-> Result {
    let (mut editor, _) = opened(file())?;
    let label = seen(&editor, "n")?;
    lifted(&mut editor, label, (label.0 + 6.0, label.1))?;
    seen(&editor, MAKES)?;
    assert_eq!(seen(&editor, "n")?, label);
    Ok(())
}

#[test]
fn a_name_that_is_a_function_is_drawn_with_a_socket_for_each_of_its_holes() -> Result {
    let mut called = file();
    called["expressions"]["rate"] = json!({ "Column": { "$arg": "by" } });
    called["nodes"][2]["args"]["predicates"] = json!([{ "$expr": "rate", "with": { "by": "nn" } }]);
    let (mut editor, _) = opened(called)?;
    let (most, by) = (middle(&editor, "most"), seen(&editor, "nn")?);
    after(&mut editor, |simulator| {
        simulator.find("@rate")?;
        simulator.find("by=")?;
        shot(simulator, &light(), "gui-call")?;
        Ok(())
    })?;
    // a socket takes a name as a field does, and what was typed in it is not lost
    carried(&mut editor, most, by)?;
    let call = &args(&editor, "kept")?["predicates"][0];
    assert_eq!(call["with"]["by"], json!({ "$value": "most" }));
    assert_eq!(
        editor
            .document()
            .values["value"],
        json!("nn")
    );

    // where a number is taken, a function is a call too, and what takes its place stands bare
    let mut called = file();
    called["expressions"]["same"] = json!({ "Literal": { "$arg": "x" } });
    called["nodes"][1]["args"]["n"] = json!({ "$expr": "same", "with": { "x": 5 } });
    let (mut editor, _) = opened(called)?;
    seen(&editor, "x=")?;
    let (most, same) = (middle(&editor, "most"), seen(&editor, "@same")?);
    carried(&mut editor, most, same)?;
    assert_eq!(args(&editor, "few")?, json!({ "n": { "$value": "most" } }));
    Ok(())
}

#[test]
fn what_a_socket_of_a_call_is_given_is_written_as_its_hole_takes_it() -> Result {
    let mut called = file();
    let mut far = serde_json::to_value(col("n").gt(lit(1)))?;
    far["BinaryExpr"]["right"] = json!({ "$arg": "most" });
    called["expressions"]["far"] = far;
    let least = serde_json::to_value(lit(3))?;
    called["nodes"][2]["args"]["predicates"] =
        json!([{ "$expr": "far", "with": { "most": least } }]);
    let (mut editor, _) = opened(called)?;
    let (most, three) = (middle(&editor, "most"), seen(&editor, "3")?);
    carried(&mut editor, most, three)?;
    let call = &args(&editor, "kept")?["predicates"][0];
    assert_eq!(
        call["with"]["most"],
        json!({ "Literal": { "$value": "most" } })
    );

    // the cross of the pill leaves the hole open, and a number is typed there
    cleared(&mut editor, "@most")?;
    let call = &args(&editor, "kept")?["predicates"][0];
    assert_eq!(call["with"], json!({}));
    numbered(&mut editor)?;
    let call = &args(&editor, "kept")?["predicates"][0];
    assert_eq!(
        call["with"]["most"],
        json!({ "Literal": { "Dyn": { "Int": 256 } } })
    );
    Ok(())
}
