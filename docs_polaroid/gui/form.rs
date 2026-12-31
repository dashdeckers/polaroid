//! The form of an open card: a line for each field of its node's args, and the edits they make.

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use iced::{Point, Rectangle, Vector};
use polaroid_form::Control;
use polaroid_gui::theme::card::{LEAST, OPEN};
use polaroid_gui::theme::tile::PAD;
use polaroid_gui::{Command, Editor, Message, Of, Turn};
use polaroid_iced::View;
use polaroid_iced::theme::board::GRIP;
use polaroid_iced::theme::{container, control, light, spacing};
use polaroid_work::{Answer, Ask, Worker};
use serde_json::{Value, json};

use crate::chain::seen;
use crate::fold::{open, turn};
use crate::iced_tests::kit::{drag, focused, pressed, shot, simulator};
use crate::mode::says;
use crate::{
    BAR,
    Result,
    SOUND,
    after,
    answered,
    document,
    dragged,
    laid,
    limit,
    opened,
    press,
    questions,
    rows,
    shown,
    told,
};

/// Where the cross at the end of a line of the form of the card laid open stands: beside the room
/// of the scroll bar.
pub(crate) const CROSS: f32 = SOUND.0 + OPEN.width - PAD - spacing::L - control::S / 2.0;

/// Returns a file of a table beside the node `block` with `args`, laid open and tall.
fn file(
    block: &str,
    args: Value,
) -> Value {
    let (mut open, beside) = laid();
    open["h"] = json!(460);
    json!({ "nodes": [
        rows("sound", beside),
        { "id": "open", "block": block, "inputs": ["sound/frame"], "args": args, "ui": open },
    ] })
}

/// Returns the editor of `file(block, args)`, and the worker it was told by.
pub(crate) fn laid_open(
    block: &str,
    args: Value,
) -> Result<(Editor, Worker)> {
    opened(file(block, args))
}

/// Returns the editor of the node `block` with `args` that reads nothing, laid open.
pub(crate) fn source(
    block: &str,
    args: Value,
) -> Result<Editor> {
    let mut fields = file(block, args);
    fields["nodes"][1]["inputs"] = json!([]);
    Ok(opened(fields)?.0)
}

/// Returns the args of the node laid open.
pub(crate) fn args(editor: &Editor) -> &Value {
    &editor
        .document()
        .nodes[1]
        .args
}

#[test]
fn an_open_card_has_a_line_for_each_field_of_its_args_and_a_tile_has_no_form() -> Result {
    let mut fields = file("unique", json!({}));
    fields["nodes"][0]["block"] = json!("unique");
    let shown = shown(fields)?;
    let forms: Vec<Vec<&str>> = shown
        .cards
        .values()
        .map(|card| {
            let fields = &card.form.fields;
            fields
                .iter()
                .map(|field| field.at.as_str())
                .collect()
        })
        .collect();
    let lines = [
        "",
        "/options",
        "/options/subset",
        "/options/maintain_order",
        "/options/keep_strategy",
    ];
    assert_eq!(forms, [vec![], lines.to_vec()]);

    // a field is set in under the object it is of, which offers its fields while it stands by
    // its default
    let (mut editor, _) = laid_open("unique", json!({}))?;
    after(&mut editor, |simulator| {
        simulator.click("3 more")?;
        Ok(())
    })?;
    let mut simulator = simulator(editor.view());
    let above = simulator
        .find("options")?
        .bounds();
    let under = simulator
        .find("subset")?
        .bounds();
    assert!(under.x > above.x && under.y > above.y);
    Ok(())
}

#[test]
fn the_controls_of_an_open_card_keep_their_place_when_its_lines_outgrow_it() -> Result {
    let control = |tall: u32| -> Result<Rectangle> {
        let (mut open, beside) = laid();
        open["h"] = json!(tall);
        let few = limit("few", json!("sound/frame"), open);
        let (editor, _) = opened(json!({ "nodes": [rows("sound", beside), few] }))?;
        let control = simulator(editor.view())
            .find("2")?
            .bounds();
        Ok(control)
    };
    // the lower card shows a part of its lines, and the other all of them
    assert_eq!(control(200)?, control(320)?);
    Ok(())
}

#[test]
fn a_number_typed_is_written_with_each_keystroke_that_reads_and_a_check_follows() -> Result {
    let (mut editor, _) = laid_open("with_row_index", json!({ "offset": 3 }))?;
    let asks = after(&mut editor, |simulator| {
        simulator.click("3")?;
        simulator.typewrite("1");
        Ok(())
    })?;
    // the digit went in where the press put the cursor
    assert!([json!(13), json!(31)].contains(&args(&editor)["offset"]));
    assert!(matches!(asks.as_slice(), [Ask::Check { revision: 1, .. }]));
    Ok(())
}

#[test]
fn what_is_typed_and_reads_as_no_value_is_not_written_and_is_dropped_when_its_field_is_left()
-> Result {
    let (mut editor, _) = laid_open("with_row_index", json!({ "offset": 3 }))?;
    let before = editor
        .document()
        .clone();
    let mut field = Point::ORIGIN;
    let asks = after(&mut editor, |simulator| {
        field = simulator
            .click("3")?
            .bounds()
            .center();
        simulator.typewrite("x");
        Ok(())
    })?;
    assert!(asks.is_empty());
    assert_eq!(editor.document(), &before);
    // the field holds what was typed, and not what the file holds
    let mut typed = simulator(editor.view());
    assert!(
        typed
            .find("3")
            .is_err()
    );
    drop(typed);

    after(&mut editor, |simulator| {
        drag(simulator, (field.x, field.y), &[], true);
        // a press on the canvas takes the focus from the field
        drag(simulator, (700.0, 520.0), &[], true);
        Ok(())
    })?;
    let mut left = simulator(editor.view());
    left.find("3")?;
    Ok(())
}

#[test]
fn a_number_that_may_be_null_is_null_once_its_field_is_emptied() -> Result {
    let emptied = |digit: &str| -> Result<Value> {
        let (mut editor, _) = laid_open("slice", json!({ "offset": 1, "length": 2 }))?;
        after(&mut editor, |simulator| {
            simulator.click(digit)?;
            simulator.tap_key(Named::End);
            simulator.tap_key(Named::Backspace);
            Ok(())
        })?;
        Ok(args(&editor).clone())
    };
    assert_eq!(emptied("2")?, json!({ "offset": 1, "length": null }));
    // the offset is no number once it is emptied, and may not be null
    assert_eq!(emptied("1")?, json!({ "offset": 1, "length": 2 }));
    Ok(())
}

#[test]
fn a_field_left_out_of_the_file_shows_its_default_and_is_written_once_it_is_typed_in() -> Result {
    let (mut editor, _) = laid_open("with_row_index", json!({}))?;
    after(&mut editor, |simulator| {
        simulator.find("0")?;
        simulator.click("index")?;
        simulator.typewrite("s");
        Ok(())
    })?;
    let name = args(&editor)["name"]
        .as_str()
        .ok_or("the name is written")?;
    assert_eq!(
        (
            name.len(),
            name.replace('s', "")
                .as_str()
        ),
        (6, "index")
    );
    // what was not typed in stays left out
    assert_eq!(args(&editor).get("offset"), None);
    Ok(())
}

#[test]
fn a_text_that_is_null_reads_null() -> Result {
    let (mut editor, _) = laid_open("unpivot", json!({ "variable_name": null }))?;
    after(&mut editor, |simulator| {
        simulator.click("null")?;
        simulator.typewrite("k");
        Ok(())
    })?;
    assert_eq!(args(&editor)["variable_name"], json!("k"));
    Ok(())
}

#[test]
fn a_tick_writes_whether_it_is_set() -> Result {
    let (mut editor, _) = laid_open("drop", json!({}))?;
    after(&mut editor, |simulator| {
        // the controls stand in a column, the tick under the pick of the input
        let column = simulator
            .find("sound/frame")?
            .bounds()
            .x;
        let line = simulator
            .find("strict")?
            .bounds()
            .center_y();
        drag(simulator, (column, line), &[], true);
        Ok(())
    })?;
    // a drop is strict where its file says nothing
    assert_eq!(args(&editor)["strict"], json!(false));
    Ok(())
}

#[test]
fn a_pick_writes_the_value_of_what_is_picked_also_under_an_object_left_out() -> Result {
    let (mut editor, _) = laid_open("unique", json!({}))?;
    after(&mut editor, |simulator| {
        simulator.click("3 more")?;
        Ok(())
    })?;
    after(&mut editor, |simulator| {
        simulator.click("Any")?;
        simulator.click("First")?;
        Ok(())
    })?;
    assert_eq!(
        args(&editor),
        &json!({ "options": { "keep_strategy": "First" } })
    );
    Ok(())
}

#[test]
fn a_choice_keeps_the_value_it_carries_when_its_own_name_is_taken() -> Result {
    let given = json!({ "path": "rows.parquet", "options": { "compression": { "Zstd": 7 } } });
    let (mut editor, _) = laid_open("write_parquet", given.clone())?;
    after(&mut editor, |simulator| {
        simulator.click("Zstd")?;
        simulator.tap_key(Named::Enter);
        Ok(())
    })?;
    assert_eq!(args(&editor), &given);
    Ok(())
}

#[test]
fn a_pick_that_holds_none_of_what_it_offers_reads_what_the_file_has_there() -> Result {
    let odd = json!({ "options": { "keep_strategy": "Often" } });
    let (mut editor, _) = laid_open("unique", odd)?;
    after(&mut editor, |simulator| {
        simulator.click("\"Often\"")?;
        simulator.click("First")?;
        Ok(())
    })?;
    assert_eq!(args(&editor)["options"]["keep_strategy"], json!("First"));
    Ok(())
}

#[test]
fn a_choice_that_holds_nothing_reads_a_pale_pick_on_a_card() -> Result {
    let none = json!({ "options": { "keep_strategy": null } });
    let (mut editor, _) = laid_open("unique", none)?;
    after(&mut editor, |simulator| {
        simulator.click("pick")?;
        simulator.typewrite("fir");
        assert!(
            simulator
                .find("pick")
                .is_err()
        );
        simulator.click("First")?;
        Ok(())
    })?;
    assert_eq!(args(&editor)["options"]["keep_strategy"], json!("First"));
    assert!(says(&editor, "First") && !says(&editor, "pick"));
    Ok(())
}

#[test]
fn a_place_of_several_kinds_has_the_pick_of_its_kind_on_a_card_too() -> Result {
    let given = json!({ "figures": "row", "layers": [], "sharex": "col" });
    let mut editor = open("plot", json!(["rows/frame"]), given)?;
    let word = editor
        .shown()
        .cards
        .values()
        .flat_map(|card| &card.form.fields)
        .find_map(|field| match &field.control {
            Control::Kind(kinds, _) if field.at.as_str() == "/sharex" => Some(
                kinds[0]
                    .label
                    .clone(),
            ),
            _ => None,
        })
        .ok_or("the field takes several kinds")?;
    let mut simulator = simulator(editor.view());
    let (kind, held) = (
        simulator
            .find(word.as_str())?
            .bounds(),
        simulator
            .find("col")?
            .bounds(),
    );
    drop(simulator);
    assert!(kind.center_y() == held.center_y() && kind.x < held.x);
    after(&mut editor, |simulator| {
        simulator.click(word.as_str())?;
        simulator.click("flag")?;
        Ok(())
    })?;
    assert_eq!(args(&editor)["sharex"], json!(false));
    Ok(())
}

#[test]
fn a_chain_goes_under_the_pick_of_its_kind_where_its_line_is_too_narrow_for_both() -> Result {
    let limits = json!([{ "Column": "moment" }, 3]);
    let given = json!({ "figures": "row", "layers": [], "x_axis": { "limits": limits } });
    let mut editor = open("plot", json!(["rows/frame"]), given)?;
    // the card is taller than what is under it of the window, so its grip is brought into sight
    let pan = Vector::new(0.0, -SOUND.1);
    editor.update(Message::View(View { pan, zoom: 1.0 }));
    // the pick of an end and what that end holds, on the card as wide as it is
    let lie = |editor: &Editor, kind: &str, held: &str| -> Result<(Rectangle, Rectangle)> {
        let mut simulator = simulator(editor.view());
        let kind = simulator
            .find(kind)?
            .bounds();
        let held = simulator
            .find(held)?
            .bounds();
        Ok((kind, held))
    };
    let (kind, chain) = lie(&editor, "Expr", "pl.col")?;
    assert!(chain.x > kind.x + kind.width && chain.y < kind.y + kind.height);
    let grip = |width: f32| (SOUND.0 + width - GRIP / 2.0, 540.0 - GRIP / 2.0);
    dragged(&mut editor, grip(520.0), grip(LEAST.width));
    let (kind, chain) = lie(&editor, "Expr", "pl.col")?;
    assert!(chain.x < kind.x + kind.width && chain.y >= kind.y + kind.height);
    let (kind, number) = lie(&editor, "number", "3")?;
    assert!(number.x > kind.x + kind.width && number.center_y() == kind.center_y());
    Ok(())
}

#[test]
fn an_edit_of_a_part_of_a_default_writes_that_default_whole_with_the_change_in_it() -> Result {
    let sort = || -> Result<(Editor, f32)> {
        let (mut editor, _) = laid_open("sort", json!({ "by": [] }))?;
        let of = |at: &str| Of::Field(at.into());
        turn(&mut editor, of("/options"), Turn::Whole, true)?;
        turn(&mut editor, of("/options/descending"), Turn::Folded, false)?;
        // the one item of the list stands between its label and that of the field after it
        let (above, under) = (
            seen(&editor, "descending")?.1,
            seen(&editor, "nulls_last")?.1,
        );
        Ok((editor, (above + under) / 2.0))
    };
    let undo = Message::Command(Command::Undo);
    let (mut editor, line) = sort()?;
    press(&mut editor, &[(SOUND.0 + 69.0, line)]);
    assert_eq!(args(&editor)["options"], json!({ "descending": [true] }));
    editor.update(undo.clone());
    assert_eq!(args(&editor), &json!({ "by": [] }));

    let (mut editor, line) = sort()?;
    press(&mut editor, &[(CROSS, line)]);
    assert_eq!(args(&editor)["options"], json!({ "descending": [] }));

    // two digits typed into what the default holds are one step, as in any field
    let path = json!({ "path": "o.parquet" });
    let (mut editor, _) = laid_open("write_parquet", path.clone())?;
    let options = || Of::Field("/options".into());
    turn(&mut editor, options(), Turn::Folded, false)?;
    turn(&mut editor, options(), Turn::Whole, true)?;
    let of = Of::Field("/options/compression".into());
    turn(&mut editor, of, Turn::Folded, false)?;
    let (above, under) = (
        seen(&editor, "compression")?.1,
        seen(&editor, "statistics")?.1,
    );
    let level = (seen(&editor, "o.parquet")?.0, (above + under) / 2.0);
    for _ in 0..2 {
        after(&mut editor, |simulator| {
            drag(simulator, level, &[], true);
            simulator.typewrite("1");
            Ok(())
        })?;
    }
    assert_eq!(
        args(&editor)["options"],
        json!({ "compression": { "Zstd": 11 } })
    );
    editor.update(undo);
    assert_eq!(args(&editor), &path);
    Ok(())
}

#[test]
fn the_plus_of_a_list_adds_an_item_and_the_cross_of_an_item_takes_it_out() -> Result {
    let (mut editor, _) = laid_open("drop", json!({ "columns": [5] }))?;
    after(&mut editor, |simulator| {
        simulator.click("+")?;
        Ok(())
    })?;
    assert_eq!(args(&editor)["columns"], json!([5, null]));

    after(&mut editor, |simulator| {
        let item = simulator
            .find("5")?
            .bounds();
        drag(simulator, (CROSS, item.center_y()), &[], true);
        Ok(())
    })?;
    assert_eq!(args(&editor)["columns"], json!([null]));
    Ok(())
}

#[test]
fn several_of_a_few_values_are_a_pick_to_a_line_on_a_card_too() -> Result {
    let document = document(file("limit", json!({})))?;
    let (mut known, _) = told(&document)?;
    known.blocks["limit"].schema = json!({ "type": "object", "properties": {
        "stats": {
            "type": "array",
            "items": { "enum": ["mean", "max", "min"] },
            "default": ["mean"],
        },
    } });
    let (mut editor, _) = Editor::open(document, None, Vec::new());
    editor.update(Message::Command(Command::Names));
    editor.update(Message::Told(Ok(Answer::Known(known))));
    // the list is left out, and is written whole with what is added
    after(&mut editor, |simulator| {
        simulator.click("+")?;
        Ok(())
    })?;
    assert_eq!(args(&editor)["stats"], json!(["mean", "max"]));
    after(&mut editor, |simulator| {
        simulator.click("max")?;
        simulator.click("min")?;
        Ok(())
    })?;
    assert_eq!(args(&editor)["stats"], json!(["mean", "min"]));
    // the cross of a pick stands after it
    after(&mut editor, |simulator| {
        let held = simulator
            .find("mean")?
            .bounds();
        let cross = held.x + held.width + spacing::XXS + control::S / 2.0;
        drag(simulator, (cross, held.center_y()), &[], true);
        Ok(())
    })?;
    assert_eq!(args(&editor)["stats"], json!(["min"]));
    Ok(())
}

#[test]
fn a_field_that_holds_nothing_has_no_cross() -> Result {
    let crossed = |editor: &mut Editor, label: &str| -> Result {
        let (_, line) = seen(editor, label)?;
        press(editor, &[(CROSS, line)]);
        Ok(())
    };
    let (mut editor, _) = laid_open("slice", json!({ "offset": 1 }))?;
    let before = editor
        .document()
        .clone();
    crossed(&mut editor, "length")?;
    assert_eq!(editor.document(), &before);

    let (mut editor, _) = laid_open("slice", json!({ "offset": 1, "length": 2 }))?;
    crossed(&mut editor, "length")?;
    assert_eq!(args(&editor), &json!({ "offset": 1, "length": null }));

    // a default that is not null is something to cross
    let mut fields = file("scan_csv", json!({}));
    // so tall that no scrollbar takes the end of its lines
    fields["nodes"][1]["ui"]["h"] = json!(900);
    let (mut editor, _) = opened(fields)?;
    turn(&mut editor, Of::Field("".into()), Turn::Whole, true)?;
    let options = || Of::Field("/options".into());
    turn(&mut editor, options(), Turn::Folded, false)?;
    turn(&mut editor, options(), Turn::Whole, true)?;
    crossed(&mut editor, "quote_char")?;
    assert_eq!(args(&editor), &json!({ "options": { "quote_char": null } }));
    Ok(())
}

#[test]
fn what_has_no_control_of_its_own_is_typed_as_json() -> Result {
    let (mut editor, _) = laid_open("drop", json!({ "columns": [5] }))?;
    after(&mut editor, |simulator| {
        simulator.click("5")?;
        simulator.typewrite("1");
        Ok(())
    })?;
    assert!([json!([15]), json!([51])].contains(&args(&editor)["columns"]));
    Ok(())
}

#[test]
fn what_is_wrong_with_an_arg_is_said_under_the_line_of_its_field() -> Result {
    let fields = file("limit", json!({ "n": "many" }));
    let shown = shown(fields.clone())?;
    let wrong = shown
        .cards
        .values()
        .find_map(|card| {
            card.wrong
                .as_deref()
        })
        .ok_or("the limit is faulty")?;
    let (editor, _) = opened(fields)?;
    let mut simulator = simulator(editor.view());
    let field = simulator
        .find("\"many\"")?
        .bounds();
    let said = simulator
        .find(wrong)?
        .bounds();
    assert!(said.y > field.y && said.y < field.y + 2.0 * field.height);
    Ok(())
}

#[test]
fn each_field_that_has_no_value_and_must_have_one_says_so_at_once() -> Result {
    let (editor, _) = laid_open("join", json!({}))?;
    let mut simulator = simulator(editor.view());
    let mut top = |text: &str| {
        Ok::<_, Box<dyn std::error::Error>>(
            simulator
                .find(text)?
                .bounds()
                .y,
        )
    };
    let (left, says, right) = (top("left_on")?, top("needs a value")?, top("right_on")?);
    assert!(left < says && says < right);
    Ok(())
}

#[test]
fn a_line_keeps_its_field_whatever_is_said_under_it() -> Result {
    let (open, _) = laid();
    let empty = json!({ "nodes": [{ "id": "open", "block": "table", "args": {}, "ui": open }] });
    // a fault that comes under the empty rows of a table, and one that goes as it is mended
    for (fields, found, aside, typed) in [
        (empty, "rows", 200.0, "["),
        (file("limit", json!({ "n": "many" })), "\"many\"", 10.0, "2"),
    ] {
        let (before, _) = opened(fields.clone())?;
        let (mut editor, mut worker) = opened(fields)?;
        let mut window = simulator(before.view());
        let at = window
            .find(found)?
            .bounds();
        drag(&mut window, (at.x + aside, at.center_y()), &[], true);
        assert_eq!(focused(&mut window), 1);
        window.simulate([pressed(
            Key::Character("a".into()),
            Modifiers::COMMAND,
        )]);
        window.typewrite(typed);
        let told: Vec<_> = window
            .drain()
            .collect();
        for message in told {
            let asks = questions(editor.update(message));
            answered(&mut editor, &mut worker, asks);
        }
        let mut window = window.rebuild(editor.view());
        assert_eq!(focused(&mut window), 1, "after {typed}");
    }
    Ok(())
}

#[test]
fn the_slot_at_the_place_of_what_is_wrong_is_outlined_as_an_error() -> Result {
    let above = json!({ "BinaryExpr": { "left": { "Column": "n" }, "op": "Gt", "right": null } });
    let shown = shown(file("filter", json!({ "predicates": [above] })))?;
    let fault = shown
        .cards
        .values()
        .find_map(|card| card.fault.as_ref())
        .ok_or("the filter is faulty at a place")?;
    // the place is that of the argument that holds nothing, deep in its expression
    assert_eq!(fault.at.as_str(), "/args/predicates/0/BinaryExpr/right");
    let outline = |is_wrong| container::slot(false, false, is_wrong)(&light()).border;
    assert!(outline(true).width > 0.0);
    assert_eq!(outline(false).width, 0.0);
    Ok(())
}

#[test]
fn the_forms_of_two_blocks_are_pictured() -> Result {
    let mut fields = file("unique", json!({}));
    fields["nodes"][1]["ui"]["h"] = json!(260);
    let below = json!({ "x": SOUND.0, "y": SOUND.1 - BAR + 280.0, "open": true, "h": 250 });
    let nodes = fields["nodes"]
        .as_array_mut()
        .ok_or("a file has nodes")?;
    nodes.push(
        json!({ "id": "dropped", "block": "drop", "inputs": ["sound/frame"],
        "args": { "columns": [{ "Column": "n" }] }, "ui": below }),
    );
    let (editor, _) = opened(fields)?;
    let mut simulator = simulator(editor.view());
    shot(&mut simulator, &light(), "gui-forms")?;
    Ok(())
}

#[test]
fn in_a_field_of_several_lines_enter_begins_the_next() -> Result {
    let mut editor = source("note", json!({ "typst": "= Wheel" }))?;
    after(&mut editor, |simulator| {
        simulator.click("= Wheel")?;
        simulator.tap_key(Named::End);
        simulator.tap_key(Named::Enter);
        simulator.typewrite("The order");
        Ok(())
    })?;
    assert_eq!(args(&editor)["typst"], json!("= Wheel\nThe order"));
    Ok(())
}

/// Returns the names of the entries of `schema_overrides` that the node laid open has.
fn typed(editor: &Editor) -> Vec<&str> {
    args(editor)["schema_overrides"]
        .as_object()
        .into_iter()
        .flat_map(|entries| entries.keys())
        .map(String::as_str)
        .collect()
}

#[test]
fn the_plus_of_a_map_adds_an_entry_to_name_and_the_cross_of_an_entry_takes_it_out() -> Result {
    let held = json!({ "path": "a.csv", "schema_overrides": { "score": "Float64" } });
    let mut editor = source("scan_csv", held)?;
    // the second press finds an entry that waits for its name, and adds none
    for _ in 0..2 {
        after(&mut editor, |simulator| {
            simulator.click("+")?;
            Ok(())
        })?;
        assert_eq!(typed(&editor), ["score", ""]);
    }
    after(&mut editor, |simulator| {
        simulator.click("score")?;
        simulator.tap_key(Named::End);
        simulator.typewrite("s1");
        Ok(())
    })?;
    assert_eq!(typed(&editor), ["scores1", ""]);
    after(&mut editor, |simulator| {
        let entry = simulator
            .find("scores1")?
            .bounds();
        drag(simulator, (CROSS, entry.center_y()), &[], true);
        Ok(())
    })?;
    assert_eq!(typed(&editor), [""]);
    Ok(())
}

#[test]
fn a_name_that_another_entry_has_is_not_written() -> Result {
    let held =
        json!({ "path": "a.csv", "schema_overrides": { "score": "Float64", "scores": "Int64" } });
    let mut editor = source("scan_csv", held.clone())?;
    after(&mut editor, |simulator| {
        simulator.click("score")?;
        simulator.tap_key(Named::End);
        simulator.typewrite("s");
        Ok(())
    })?;
    assert_eq!(args(&editor), &held);
    Ok(())
}

/// Types `text` over what the node laid open in `editor` shows as `shown`, and tells Enter.
fn typed_over(
    editor: &mut Editor,
    shown: &str,
    text: &str,
) -> Result {
    after(editor, |simulator| {
        simulator.click(shown)?;
        simulator.typewrite(text);
        simulator.tap_key(Named::Enter);
        Ok(())
    })?;
    Ok(())
}

/// Returns the node `block` with `args` laid open beside a table of the one column `speed`, which
/// it reads, and the worker that checked them.
fn reading_speed(
    block: &str,
    args: Value,
) -> Result<(Editor, Worker)> {
    let mut fields = file(block, args);
    fields["nodes"][0]["args"]["rows"] = json!({ "speed": [3, 1, 2] });
    opened(fields)
}

#[test]
fn a_column_is_picked_among_those_of_the_input_and_what_none_of_them_has_is_typed_whole() -> Result
{
    let gone = json!({ "columns": [{ "Column": "gone" }] });
    let (mut editor, mut worker) = reading_speed("drop", gone)?;
    let asks = after(&mut editor, |simulator| {
        simulator.click("gone")?;
        simulator.click("speed")?;
        Ok(())
    })?;
    assert_eq!(args(&editor)["columns"], json!([{ "Column": "speed" }]));
    answered(&mut editor, &mut worker, asks);
    // no letter of a name is written before Enter
    let asks = after(&mut editor, |simulator| {
        simulator.click("speed")?;
        simulator.typewrite("^z.*$");
        Ok(())
    })?;
    assert!(asks.is_empty());
    typed_over(&mut editor, "speed", "^z.*$")?;
    assert_eq!(args(&editor)["columns"], json!([{ "Column": "^z.*$" }]));
    Ok(())
}

#[test]
fn the_key_of_an_entry_is_picked_among_the_columns_of_the_input() -> Result {
    // the value of an entry is a new name, and no column whatever its key
    let gone = json!({ "mapping": { "gone": "new", "Column": "old" } });
    let (mut editor, _) = reading_speed("rename", gone)?;
    typed_over(&mut editor, "gone", "spe")?;
    after(&mut editor, |simulator| {
        simulator.click("old")?;
        simulator.tap_key(Named::End);
        simulator.typewrite("er");
        Ok(())
    })?;
    assert_eq!(
        args(&editor)["mapping"],
        json!({ "speed": "new", "Column": "older" })
    );
    Ok(())
}

#[test]
fn the_keys_of_a_join_are_picked_each_among_the_columns_of_its_own_input() -> Result {
    let (mut open, beside) = laid();
    open["h"] = json!(460);
    let table = |id: &str, column: &str| {
        let rows = json!({ column: [1] });
        json!({ "id": id, "block": "table", "args": { "rows": rows }, "ui": beside })
    };
    let args = json!({ "left_on": [{ "Column": "one" }], "right_on": [{ "Column": "two" }] });
    let inputs = ["sound/frame", "other/frame"];
    let (editor, _) = opened(json!({ "nodes": [
        table("sound", "speed"),
        table("other", "weight"),
        { "id": "open", "block": "join", "inputs": inputs, "args": args, "ui": open },
    ] }))?;
    for (held, offered, lacks) in [
        ("one", "speed", "weight"),
        ("two", "weight", "speed"),
    ] {
        let mut simulator = simulator(editor.view());
        simulator.click(held)?;
        simulator.find(offered)?;
        assert!(
            simulator
                .find(lacks)
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn the_rows_of_a_table_stay_a_list_of_lines_whatever_is_typed_in_them() -> Result {
    let rows = json!({ "rows": [{ "temp": 41 }, { "temp": 42 }] });
    let mut editor = source("table", rows)?;
    // the last finds the line of a cell again, after the rows have come to have other keys
    for (shown, typed) in [
        ("42", "0"),
        ("temp", "s"),
        ("420", "x"),
    ] {
        after(&mut editor, |simulator| {
            simulator.click(shown)?;
            simulator.tap_key(Named::End);
            simulator.typewrite(typed);
            Ok(())
        })?;
    }
    assert_eq!(
        args(&editor)["rows"],
        json!([{ "temps": 41 }, { "temp": "420x" }])
    );
    Ok(())
}
