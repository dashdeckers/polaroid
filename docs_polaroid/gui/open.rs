//! A card laid open: its head, and the lines of its inputs and its outputs.

use std::path::Path;

use iced::Point;
use iced::keyboard::Key;
use iced::keyboard::key::Named;
use polaroid_core::{Document, FrameId};
use polaroid_gui::theme::tile::{GAP, PAD, PLATE};
use polaroid_gui::{Card, Command, Editor, Message};
use polaroid_iced::theme::table::HEADER;
use polaroid_iced::theme::{control, light};
use polaroid_work::{Ask, Worker};
use serde_json::{Value, json};

use crate::file::place;
use crate::form::{CROSS, laid_open};
use crate::iced_tests::kit::{drag, focused, shot, simulator};
use crate::mode::{click, says, take};
use crate::window::Window;
use crate::{
    BAR,
    Result,
    SOUND,
    after,
    answered,
    document,
    laid,
    limit,
    opened,
    press,
    questions,
    rows,
};

/// Returns a group of two inputs that gives the two outputs `all` and `one`.
fn pair() -> Value {
    json!({ "nodes": [
        { "id": "left", "block": "input" },
        { "id": "right", "block": "input" },
        { "id": "both", "block": "concat", "inputs": ["left/frame", "right/frame"] },
        { "id": "all", "block": "output", "inputs": ["both/frame"] },
        { "id": "one", "block": "output", "inputs": ["left/frame"] },
    ] })
}

#[test]
fn an_id_typed_is_given_with_enter_and_what_read_its_node_reads_it_still() -> Result {
    let (open, beside) = laid();
    let nodes = json!([
        rows("sound", open),
        limit("reads", json!("sound/frame"), beside)
    ]);
    let (mut editor, _) = opened(json!({ "nodes": nodes }))?;
    let asks = after(&mut editor, |simulator| {
        simulator.click("sound")?;
        simulator.typewrite("x");
        simulator.tap_key(Named::Enter);
        Ok(())
    })?;

    let nodes = &editor
        .document()
        .nodes;
    let id = nodes[0]
        .id
        .to_string();
    // the letter went in where the press put the cursor
    assert_eq!(
        (
            id.len(),
            id.replace('x', "")
                .as_str()
        ),
        (6, "sound")
    );
    assert_eq!(
        nodes[1].inputs,
        [Some(FrameId::new(
            id.as_str().into(),
            "frame"
        ))]
    );
    assert!(matches!(asks.as_slice(), [Ask::Check { revision: 1, .. }]));
    let mut simulator = simulator(editor.view());
    simulator.find(id.as_str())?;
    Ok(())
}

/// Returns the nodes `sound`, laid open, and `soundx`, which reads it.
fn sounds() -> Value {
    let (open, beside) = laid();
    json!({ "nodes": [
        rows("sound", open),
        limit("soundx", json!("sound/frame"), beside)
    ] })
}

/// Types `letter` at the end of the id `sound` in `editor`, and returns where its field is.
fn typed(
    editor: &mut Editor,
    letter: &str,
) -> Result<(f32, f32)> {
    let mut field = Point::ORIGIN;
    after(editor, |simulator| {
        field = simulator
            .click("sound")?
            .bounds()
            .center();
        simulator.tap_key(Named::End);
        simulator.typewrite(letter);
        Ok(())
    })?;
    Ok((field.x, field.y))
}

/// Returns the ids of the nodes of `document`.
fn ids(document: &Document) -> Vec<&str> {
    document
        .nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect()
}

#[test]
fn an_id_typed_is_given_when_its_field_is_left_too_and_one_that_is_refused_is_dropped_then()
-> Result {
    let leave = |editor: &mut Editor, field| {
        after(editor, |simulator| {
            drag(simulator, field, &[], true);
            // a press on the canvas takes the focus from the field
            drag(simulator, (700.0, 500.0), &[], true);
            Ok(())
        })
    };
    let (mut editor, _) = opened(sounds())?;
    let field = typed(&mut editor, "y")?;
    assert_eq!(ids(editor.document()), ["sound", "soundx"]);
    leave(&mut editor, field)?;
    assert_eq!(ids(editor.document()), ["soundy", "soundx"]);

    for is_entered in [false, true] {
        let (mut editor, _) = opened(sounds())?;
        let before = editor
            .document()
            .clone();
        let field = typed(&mut editor, "x")?;
        if is_entered {
            after(&mut editor, |simulator| {
                drag(simulator, field, &[], true);
                simulator.tap_key(Named::Enter);
                Ok(())
            })?;
        }
        assert!(!says(&editor, "sound"));
        assert_eq!(says(&editor, "the id `soundx` is taken"), is_entered);
        leave(&mut editor, field)?;
        assert_eq!(editor.document(), &before);
        assert!(says(&editor, "sound"));
        // one that was refused at Enter is not asked for again
        assert_eq!(says(&editor, "the id `soundx` is taken"), !is_entered);
    }
    Ok(())
}

#[test]
fn why_the_file_refuses_what_was_entered_goes_from_the_foot_when_its_field_is_left() -> Result {
    let taken = "the id `soundx` is taken";
    let (mut editor, _) = opened(sounds())?;
    let field = typed(&mut editor, "x")?;
    after(&mut editor, |simulator| {
        drag(simulator, field, &[], true);
        simulator.tap_key(Named::Enter);
        Ok(())
    })?;
    assert!(says(&editor, taken));
    // a press into the field, and one on the canvas, which takes the focus from it
    let left = [field, (700.0, 500.0)];
    press(&mut editor, &left);
    assert!(!says(&editor, taken));

    // what is given only as the field is left is refused then, and the next that is left ends it
    typed(&mut editor, "x")?;
    press(&mut editor, &left);
    assert!(says(&editor, taken));
    // why something else could not be done is of no field, and stays
    let full = "the disk is full";
    editor.update(Message::Saved(Err(full.to_owned())));
    press(&mut editor, &left);
    assert!(!says(&editor, taken) && says(&editor, full));

    // what opens over the window leaves the field too
    let mut window = windowed("over-refused", sounds())?;
    let field = middle(&mut window, "sound", true)?;
    window.click(field);
    window.key(Key::Named(Named::End), None);
    window.typewrite("x");
    window.key(Key::Named(Named::Enter), None);
    middle(&mut window, taken, false)?;
    let board = window.board();
    right(
        &mut window,
        Point::new(board.center_x(), board.y + board.height - 60.0),
    );
    middle(&mut window, "sound", true)?;
    assert!(middle(&mut window, taken, false).is_err());
    Ok(())
}

#[test]
fn a_command_is_done_to_what_is_typed_as_if_its_field_were_left() -> Result {
    let open = |name| {
        let path = place(name)?;
        let document = document(sounds())?;
        document.save(&path)?;
        let (mut editor, deeds) = Editor::open(document, Some(path.clone()), Vec::new());
        let mut worker = Worker::new(polaroid_builtins::blocks(), Err("no user".to_owned()));
        answered(&mut editor, &mut worker, questions(deeds));
        Ok::<_, Box<dyn std::error::Error>>((editor, path))
    };
    let (mut editor, path) = open("typed")?;
    assert!(!editor.takes(Command::Save));
    typed(&mut editor, "y")?;
    assert!(editor.takes(Command::Save));
    click(&mut editor, "Save")?;
    assert_eq!(ids(&Document::load(&path)?), ["soundy", "soundx"]);

    let (mut editor, _) = open("undone-id")?;
    let before = editor
        .document()
        .clone();
    typed(&mut editor, "y")?;
    editor.update(Message::Command(Command::Undo));
    assert_eq!(editor.document(), &before);
    let is_open = |card: &Card| card.id.as_str() == "sound" && card.is_open;
    assert!(
        editor
            .shown()
            .cards
            .values()
            .any(is_open)
    );
    editor.update(Message::Command(Command::Redo));
    assert_eq!(ids(editor.document()), ["soundy", "soundx"]);

    // an id that is refused keeps no command from the rest of the file
    let (mut editor, path) = open("refused-id")?;
    take(&mut editor, 1);
    typed(&mut editor, "x")?;
    click(&mut editor, "Save")?;
    let saved = Document::load(&path)?;
    assert_eq!(ids(&saved), ["sound", "soundx"]);
    assert_eq!(saved.nodes[1].args["n"], json!(1));
    Ok(())
}

#[test]
fn a_press_takes_the_focus_from_every_field_it_is_not_on() -> Result {
    let (mut editor, _) = laid_open("with_row_index", json!({ "name": "row", "offset": 3 }))?;
    editor.update(Message::Command(Command::Names));
    // in a card either way round, and between a card and the sidebar
    after(&mut editor, |simulator| {
        for pressed in [
            "3", "row", "3", "search", "row",
        ] {
            simulator.click(pressed)?;
            assert_eq!(focused(simulator), 1, "after a press on {pressed}");
        }
        Ok(())
    })?;
    Ok(())
}

/// Returns a window on `fields`, written in a folder for the test `name`.
pub(crate) fn windowed(
    name: &str,
    fields: Value,
) -> Result<Window> {
    let path = place(name)?;
    document(fields)?.save(&path)?;
    Ok(Window::open(
        &path,
        Err("no user".to_owned()),
        Path::new(env!("CARGO_TARGET_TMPDIR")),
    ))
}

/// Returns the middle of the first text `text` that `window` shows, or of the first field that
/// holds it.
pub(crate) fn middle(
    window: &mut Window,
    text: &str,
    is_field: bool,
) -> Result<Point> {
    let seen = window
        .look()
        .into_iter()
        .find(|seen| seen.text == text && seen.is_field == is_field);
    Ok(seen
        .ok_or_else(|| format!("`{text}` is shown"))?
        .bounds
        .center())
}

/// Returns whether `window` shows all the cards of its canvas, each whole.
pub(crate) fn is_whole(window: &mut Window) -> bool {
    let board = window.board();
    let cards: Vec<_> = window
        .editor()
        .shown()
        .cards
        .values()
        .map(|card| card.bounds)
        .collect();
    cards
        .into_iter()
        .all(|bounds| {
            window
                .onto(bounds)
                .is_within(&board)
        })
}

/// Presses the right button at `at` in `window`.
pub(crate) fn right(
    window: &mut Window,
    at: Point,
) {
    window.move_to(at);
    window.event_right(true);
    window.event_right(false);
}

/// Returns what each field of `window` that has the focus holds, or its placeholder.
pub(crate) fn typed_in(window: &mut Window) -> Vec<String> {
    window
        .look()
        .into_iter()
        .filter(|seen| seen.is_focused)
        .map(|seen| seen.text)
        .collect()
}

#[test]
fn what_opens_over_the_window_takes_the_focus_from_the_field_under_it() -> Result {
    let file = crate::carry::file;
    // a point of the canvas under the cards
    let background = |window: &mut Window| {
        let board = window.board();
        Point::new(board.center_x(), board.y + board.height - 60.0)
    };
    // the lens is in the lower right corner of the window
    let lens = |window: &mut Window| {
        let size = window.size();
        Point::new(size.width - 26.0, size.height - 26.0)
    };
    for (what, focused) in [
        ("menu", vec![]),
        ("lens", vec![]),
        ("picker", vec!["new tag"]),
    ] {
        let mut window = windowed(&format!("over-{what}"), file())?;
        let before = window.document();
        let field = middle(&mut window, "2", true)?;
        window.click(field);
        assert_eq!(typed_in(&mut window), ["2"]);
        match what {
            "menu" => {
                let at = background(&mut window);
                right(&mut window, at);
            }
            "lens" => {
                let at = lens(&mut window);
                window.click(at);
            }
            _ => {
                let at = middle(&mut window, "wide", false)?;
                right(&mut window, at);
            }
        }
        assert_eq!(typed_in(&mut window), focused, "{what}");
        window.typewrite("x");
        assert_eq!(window.document(), before, "{what}");
    }

    // an id typed is given
    let mut window = windowed("over-id", file())?;
    let field = middle(&mut window, "few", true)?;
    window.click(field);
    window.key(Key::Named(Named::End), None);
    window.typewrite("y");
    assert_eq!(window.document()["nodes"][1]["id"], "few");
    let at = background(&mut window);
    right(&mut window, at);
    assert_eq!(window.document()["nodes"][1]["id"], "fewy");
    middle(&mut window, "fewy", true)?;

    // and a name typed for an entry is dropped
    let mut window = windowed("over-name", file())?;
    let name = middle(&mut window, "wide", false)?;
    window.double_click(name);
    let field = middle(&mut window, "wide", true)?;
    window.click(field);
    window.key(Key::Named(Named::End), None);
    window.typewrite("r");
    middle(&mut window, "wider", true)?;
    let at = background(&mut window);
    right(&mut window, at);
    middle(&mut window, "wide", true)?;
    assert_eq!(window.document()["expressions"], file()["expressions"]);
    Ok(())
}

#[test]
fn the_switch_of_an_open_card_switches_its_node_off_and_on_again() -> Result {
    let (open, beside) = laid();
    let nodes = json!([
        limit("few", json!("sound/frame"), open),
        rows("sound", beside)
    ]);
    let (mut editor, mut worker) = opened(json!({ "nodes": nodes }))?;
    // the switch stands right of the field of the id
    let switch = |editor: &Editor| {
        let id = simulator(editor.view())
            .find("few")?
            .bounds();
        Ok::<_, Box<dyn std::error::Error>>((id.x + id.width + GAP + 16.0, id.center_y()))
    };
    let at = switch(&editor)?;
    let asks = press(&mut editor, &[at]);
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .enabled,
        json!(false)
    );
    assert!(matches!(asks.as_slice(), [Ask::Check { revision: 1, .. }]));

    crate::answered(&mut editor, &mut worker, asks);
    let at = switch(&editor)?;
    press(&mut editor, &[at]);
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .enabled,
        json!(true)
    );
    Ok(())
}

#[test]
fn a_card_whose_node_is_always_on_has_no_switch() -> Result {
    let (open, _) = laid();
    let off = |mut node: Value| {
        node["enabled"] = json!(false);
        node
    };
    let few = || limit("few", json!(null), open.clone());
    let sound = || rows("sound", open.clone());
    let both = || json!({ "id": "both", "block": "pair", "ui": open });
    // the field of the id is as wide as the switch beside it leaves it
    let width = |node: Value| -> Result<f32> {
        let id = node["id"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let file = json!({ "groups": { "pair": pair() }, "nodes": [node] });
        let (editor, _) = opened(file)?;
        Ok(simulator(editor.view())
            .find(id.as_str())?
            .bounds()
            .width)
    };
    let beside_a_switch = width(few())?;
    assert!(width(sound())? > beside_a_switch);
    assert!(width(both())? > beside_a_switch);
    // a wire that a table has no input for gives it none
    let mut stray = sound();
    stray["inputs"] = json!([null]);
    assert!(width(stray)? > beside_a_switch);
    // one that a file has off can be switched on, and the core lets an unknown block be off
    assert_eq!(width(off(sound()))?, beside_a_switch);
    let odd = json!({ "id": "odd", "block": "no_such_block", "ui": open });
    assert_eq!(width(odd)?, beside_a_switch);
    Ok(())
}

#[test]
fn an_input_of_an_open_card_picks_the_frame_it_reads_from_those_of_the_other_nodes() -> Result {
    let (open, beside) = laid();
    let nodes = json!([
        limit("loose", json!(null), open),
        rows("sound", beside)
    ]);
    let (mut editor, _) = opened(json!({ "nodes": nodes }))?;
    let asks = after(&mut editor, |simulator| {
        simulator.click("unwired")?;
        // a node reads no frame of its own
        assert!(
            simulator
                .find("loose/frame")
                .is_err()
        );
        simulator.click("sound/frame")?;
        Ok(())
    })?;
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .inputs,
        [Some(FrameId::new(
            "sound".into(),
            "frame"
        ))]
    );
    assert!(matches!(asks.as_slice(), [Ask::Check { revision: 1, .. }]));
    Ok(())
}

#[test]
fn the_cross_of_an_input_unwires_it() -> Result {
    let (open, beside) = laid();
    let nodes = json!([
        limit("few", json!("sound/frame"), open),
        rows("sound", beside)
    ]);
    let (mut editor, _) = opened(json!({ "nodes": nodes }))?;
    after(&mut editor, |simulator| {
        let line = simulator
            .find("sound/frame")?
            .bounds();
        drag(simulator, (CROSS, line.center_y()), &[], true);
        Ok(())
    })?;
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .inputs,
        []
    );
    Ok(())
}

#[test]
fn each_of_several_outputs_has_a_line_whose_name_shows_it_and_whose_table_keeps_it() -> Result {
    let (open, _) = laid();
    let (mut editor, _) = opened(json!({
        "groups": { "pair": pair() },
        "nodes": [{ "id": "both", "block": "pair", "ui": open }],
    }))?;
    after(&mut editor, |simulator| {
        simulator.click("one")?;
        Ok(())
    })?;
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .ui["frame"],
        json!("one")
    );

    after(&mut editor, |simulator| {
        let name = simulator
            .find("one")?
            .bounds();
        // the small table of the line stands right of the name
        let table = name.x + name.width + PAD + GAP + control::S / 2.0;
        drag(simulator, (table, name.center_y()), &[], true);
        Ok(())
    })?;
    let kept: Vec<String> = editor
        .document()
        .keep
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(kept, ["both/one"]);
    Ok(())
}

#[test]
fn the_least_open_card_holds_its_id_a_line_and_the_head_of_its_table() -> Result {
    let (mut open, beside) = laid();
    open["w"] = json!(1);
    open["h"] = json!(1);
    let least = limit("samples", json!("sound/frame"), open);
    let (editor, _) = opened(json!({ "nodes": [least, rows("sound", beside)] }))?;
    let mut simulator = simulator(editor.view());
    let id = simulator
        .find("samples")?
        .bounds();
    assert!(id.width >= 60.0);
    // the lines and the table share what is under the head
    let card = editor.shown().cards[0].bounds;
    let half = (card.height - 2.0 * PAD - PLATE.height - 2.0 * GAP) / 2.0;
    assert!(half >= HEADER);
    shot(&mut simulator, &light(), "gui-open-least")?;
    Ok(())
}

#[test]
fn an_open_card_says_what_its_block_says_of_itself_and_is_pictured() -> Result {
    let (open, beside) = laid();
    let mut open = open;
    open["h"] = json!(200);
    let below = json!({ "x": SOUND.0, "y": SOUND.1 - BAR + 220.0, "open": true, "h": 240 });
    let fields = json!({
        "groups": { "pair": pair() },
        "keep": ["both/one"],
        "nodes": [
            limit("loose", json!("sound/frame"), open),
            rows("sound", beside),
            { "id": "both", "block": "pair", "inputs": ["sound/frame"], "ui": below },
        ],
    });
    let (editor, _) = opened(fields)?;
    let mut simulator = simulator(editor.view());
    // what the doc comment of the block says
    simulator.find("Keeps the first `n` rows.")?;
    shot(&mut simulator, &light(), "gui-open")?;
    Ok(())
}
