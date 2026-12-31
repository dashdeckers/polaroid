//! A group on the canvas: its nodes in place of the file's, and the way back out.

use std::sync::Arc;

use iced::keyboard::key::Named;
use iced::{Point, Rectangle, Size, event};
use polaroid_core::{Document, FrameId};
use polaroid_edit::{Edit, List};
use polaroid_gui::theme::tile::SIZE;
use polaroid_gui::{Canvas, Command, Deed, Editor, Message, Status, clipboard};
use polaroid_iced::View;
use polaroid_iced::theme::control::S;
use polaroid_iced::theme::{LIGHT, light};
use polaroid_work::{Answer, Ask, Worker};
use serde_json::{Value, json};

use crate::card::control;
use crate::iced_tests::kit::{drag, is_alike, shot, simulator};
use crate::mode::says;
use crate::open::{is_whole, windowed};
use crate::select::shift;
use crate::tags::right;
use crate::{
    BAR,
    Result,
    after,
    answered,
    document,
    dragged,
    limit,
    opened,
    press,
    questions,
    rows,
    told,
};

/// Returns where the tile at `nth` of a row lies, 200 apart.
fn lies(nth: i64) -> Value {
    json!({ "x": 20 + 200 * nth, "y": 20 })
}

/// Returns a point of the window on the plate of the tile at `nth` of the row.
fn on(nth: usize) -> (f32, f32) {
    (60.0 + 200.0 * nth as f32, 60.0 + BAR)
}

/// Returns `at` of the window while a group is shown: the crumbs are a strip as tall as the bar.
fn under((x, y): (f32, f32)) -> (f32, f32) {
    (x, y + BAR)
}

/// Returns a table `a`, a card `t` of the group `trim` that reads it, and a limit `c` of what
/// that gives, with `more` of a file: the group is an input `in`, a limit `first` of it and an
/// output `out` of that.
pub(crate) fn file(more: Value) -> Value {
    let card = json!({ "id": "t", "block": "trim", "inputs": ["a/frame"], "ui": lies(1) });
    let ends = |id: &str, block: &str, nth| json!({ "id": id, "block": block, "ui": lies(nth) });
    let mut out = ends("out", "output", 2);
    out["inputs"] = json!(["first/frame"]);
    let mut file = json!({
        "nodes": [rows("a", lies(0)), card, limit("c", json!("t/out"), lies(2))],
        "groups": { "trim": { "nodes": [
            ends("in", "input", 0),
            limit("first", json!("in/frame"), lies(1)),
            out,
        ] } },
    });
    file.as_object_mut()
        .into_iter()
        .zip(more.as_object())
        .for_each(|(file, more)| file.extend(more.clone()));
    file
}

/// Returns the editor of the file with `more`, its canvas showing the group of the card `t`:
/// that card was pressed twice, and the group is shown at the corner of the canvas.
fn inside(more: Value) -> Result<(Editor, Worker)> {
    let (mut editor, worker) = opened(file(more))?;
    press(&mut editor, &[on(1), on(1)]);
    editor.update(Message::View(View::default()));
    Ok((editor, worker))
}

/// Returns the id of each card of `editor` with how it stands.
fn stand(editor: &Editor) -> Vec<(&str, Status)> {
    editor
        .shown()
        .cards
        .values()
        .map(|card| (card.id.as_str(), card.status))
        .collect()
}

/// Tells `editor` each of `commands` and has `worker` answer what it asks then.
fn tell(
    editor: &mut Editor,
    worker: &mut Worker,
    commands: &[Command],
) {
    for command in commands {
        let asks = questions(editor.update(Message::Command(*command)));
        answered(editor, worker, asks);
    }
}

/// Returns the frames a Run of `editor` asks for now, in the order of their names, and has
/// `worker` answer it.
fn run(
    editor: &mut Editor,
    worker: &mut Worker,
) -> Vec<String> {
    let asks = questions(editor.update(Message::Command(Command::Run)));
    let frames = asks
        .iter()
        .filter_map(|ask| match ask {
            Ask::Collect { frames, .. } => Some(frames),
            _ => None,
        });
    let mut frames: Vec<String> = frames
        .flatten()
        .map(|want| {
            want.frame
                .to_string()
        })
        .collect();
    frames.sort();
    answered(editor, worker, asks);
    frames
}

#[test]
fn a_plate_without_a_figure_bears_a_box_on_a_line() -> Result {
    let (editor, _) = opened(file(json!({})))?;
    let icon = &editor.shown().cards[0].icon;
    assert_eq!((icon.boxes.len(), icon.lines.len()), (1, 1));
    let mut simulator = simulator(editor.view());
    let shot = shot(&mut simulator, &light(), "gui-icon")?;
    // the line runs through the middle of the plate, and the box in the middle hides it there
    let (x, y) = on(0);
    let middle = (x + 30.0, y + 10.5);
    assert!(is_alike(
        shot.at(middle.0 - 45.0, middle.1),
        LIGHT.on_surface_variant
    ));
    assert!(is_alike(
        shot.at(middle.0, middle.1),
        LIGHT.surface_container_lowest
    ));
    Ok(())
}

#[test]
fn the_plate_of_a_group_card_bears_the_nodes_of_its_group_as_they_lie_and_their_wires() -> Result {
    let (editor, _) = opened(file(json!({})))?;
    let icon = &editor.shown().cards[1].icon;
    let tile = |nth: f32| Rectangle::new(Point::new(20.0 + 200.0 * nth, 20.0), SIZE);
    assert_eq!(
        icon.boxes,
        [
            tile(0.0),
            tile(1.0),
            tile(2.0)
        ]
    );
    // a wire leaves the middle of the right side of a tile for that of the left side of the next
    let wire = |from: f32| {
        let side = |tile: Rectangle, across| Point::new(tile.x + across, tile.center_y());
        (side(tile(from), SIZE.width), side(tile(from + 1.0), 0.0))
    };
    assert_eq!(icon.lines, [wire(0.0), wire(1.0)]);
    Ok(())
}

#[test]
fn a_double_press_on_the_card_of_a_group_shows_its_nodes_as_they_stand_under_that_card() -> Result {
    let (editor, _) = inside(json!({}))?;
    assert_eq!(*editor.canvas(), Canvas::Inside("t".into()));
    let found = [
        ("in", Status::Checked),
        ("first", Status::Checked),
        ("out", Status::Checked),
    ];
    assert_eq!(stand(&editor), found);
    let frame = |card: usize| {
        let card = &editor.shown().cards[card];
        let output = &card.outputs[0];
        Some((
            output
                .frame
                .to_string(),
            output
                .path
                .as_ref()?
                .to_string(),
        ))
    };
    // a frame is read by its node's id, and the workers know it by the path of its node
    assert_eq!(
        frame(1),
        Some(("first/frame".into(), "t/first/frame".into()))
    );
    assert!(!editor.takes(Command::Group));
    Ok(())
}

#[test]
fn the_crumbs_say_the_way_from_the_file_and_a_step_pressed_or_leave_shows_what_is_further_out()
-> Result {
    let (mut editor, _) = inside(json!({}))?;
    after(&mut editor, |window| {
        shot(window, &light(), "gui-group")?;
        window.find("t (trim)")?;
        Ok(())
    })?;
    after(&mut editor, |window| {
        window.click("untitled")?;
        Ok(())
    })?;
    assert_eq!(*editor.canvas(), Canvas::File);
    assert!(
        simulator(editor.view())
            .find("untitled")
            .is_err()
    );
    assert!(!editor.takes(Command::Leave));
    press(&mut editor, &[on(1), on(1)]);
    assert!(editor.takes(Command::Leave));
    editor.update(Message::Command(Command::Leave));
    assert_eq!(*editor.canvas(), Canvas::File);
    Ok(())
}

#[test]
fn a_group_is_shown_with_all_its_cards_and_what_is_further_out_where_it_was_left() -> Result {
    let mut far = file(json!({}));
    for nth in 0..3 {
        far["groups"]["trim"]["nodes"][nth]["ui"] = json!({ "x": 2020 + 2000 * nth, "y": 1020 });
    }
    let mut window = windowed("group-whole", far)?;
    window.wheel(1.0);
    let left = window
        .editor()
        .board();
    let plate = Rectangle::new(Point::new(260.0, 60.0), Size::ZERO);
    // a group that is entered again is shown whole again
    for _ in 0..2 {
        let at = window
            .onto(plate)
            .position();
        window.double_click(at);
        assert_eq!(
            *window
                .editor()
                .canvas(),
            Canvas::Inside("t".into())
        );
        assert!(is_whole(&mut window));
        window.wheel(3.0);
        assert!(!is_whole(&mut window));
        window.command(Command::Leave);
        assert_eq!(
            window
                .editor()
                .board(),
            left
        );
    }
    Ok(())
}

#[test]
fn an_edit_inside_a_group_changes_the_group_and_a_canvas_whose_card_is_gone_shows_the_file()
-> Result {
    let (mut editor, _) = inside(json!({}))?;
    let before = editor
        .document()
        .nodes
        .clone();
    let (x, y) = under(on(1));
    dragged(&mut editor, (x, y), (x, y + 100.0));
    let group = |editor: &Editor| {
        editor
            .document()
            .groups["trim"]
            .nodes
            .clone()
    };
    assert_eq!(group(&editor)[1].ui, json!({ "x": 220, "y": 120 }));
    assert_eq!(
        editor
            .document()
            .nodes,
        before
    );
    editor.update(Message::Command(Command::SelectAll));
    editor.update(Message::Command(Command::Delete));
    assert_eq!(group(&editor), []);
    assert_eq!(*editor.canvas(), Canvas::Inside("t".into()));
    editor.update(Message::Edit(Edit::Remove(List::File, vec![1])));
    assert_eq!(*editor.canvas(), Canvas::File);
    assert_eq!(stand(&editor).len(), 2);
    Ok(())
}

#[test]
fn a_frame_inside_a_group_card_is_kept_by_the_window_alone_and_a_run_collects_it() -> Result {
    let (mut editor, mut worker) = inside(json!({}))?;
    let nothing = "There is nothing to run: no frame is kept and no node writes, or each is stopped, \
                   not enabled or waiting for a wire.";
    assert_eq!(run(&mut editor, &mut worker), Vec::<String>::new());
    assert!(says(&editor, nothing));
    editor.update(Message::Command(Command::SelectAll));
    tell(&mut editor, &mut worker, &[Command::Keep]);
    assert!(!says(&editor, nothing));
    assert_eq!(
        editor
            .document()
            .keep,
        [FrameId::new(
            "t".into(),
            "out"
        )]
    );
    let kept = |editor: &Editor| {
        let cards = &editor.shown().cards;
        cards
            .values()
            .map(|card| {
                card.outputs
                    .iter()
                    .any(|output| output.is_kept)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(kept(&editor), [true; 3]);
    let asked = run(&mut editor, &mut worker);
    assert_eq!(
        asked,
        [
            "t/first/frame",
            "t/in/frame",
            "t/out"
        ]
    );
    assert_eq!(stand(&editor)[1], ("first", Status::Ran));
    // out on the file the card keeps its output alone, and a Run still collects what was ticked
    tell(&mut editor, &mut worker, &[Command::Leave]);
    assert_eq!(kept(&editor), [false, true, false]);
    assert_eq!(run(&mut editor, &mut worker), asked);
    Ok(())
}

#[test]
fn an_output_of_a_group_is_the_frame_of_its_card_inside_and_outside_alike() -> Result {
    let (mut editor, mut worker) = inside(json!({ "keep": ["t/out"] }))?;
    assert_eq!(run(&mut editor, &mut worker), ["t/out"]);
    let out = editor.shown().cards[2].clone();
    assert_eq!((out.id.as_str(), out.status), ("out", Status::Ran));
    assert!(out.outputs[0].is_kept);
    after(&mut editor, |window| {
        window.simulate(shift());
        drag(window, under(on(2)), &[], true);
        Ok(())
    })?;
    tell(&mut editor, &mut worker, &[Command::Keep]);
    assert_eq!(
        editor
            .document()
            .keep,
        []
    );
    Ok(())
}

#[test]
fn a_frame_kept_inside_a_group_card_stays_kept_when_its_node_or_a_card_on_the_way_to_it_is_renamed()
-> Result {
    let (mut editor, mut worker) = inside(json!({}))?;
    let select = |editor: &mut Editor, at| {
        after(editor, |window| {
            window.simulate(shift());
            drag(window, at, &[], true);
            Ok(())
        })
    };
    // the press says where in the id the letter goes: at its start, which no tile beside it covers
    let rename = |editor: &mut Editor, worker: &mut Worker, id: &str| {
        editor.update(Message::Command(Command::OpenClose));
        let asks = after(editor, |window| {
            let field = window
                .find(id)?
                .bounds();
            drag(window, (field.x + 4.0, field.center_y()), &[], true);
            window.typewrite("x");
            window.tap_key(Named::Enter);
            Ok(())
        })?;
        answered(editor, worker, asks);
        Ok::<_, Box<dyn std::error::Error>>(())
    };
    select(&mut editor, under(on(1)))?;
    tell(&mut editor, &mut worker, &[Command::Keep]);
    assert_eq!(run(&mut editor, &mut worker), ["t/first/frame"]);

    rename(&mut editor, &mut worker, "first")?;
    let node = editor
        .document()
        .groups["trim"]
        .nodes[1]
        .id
        .clone();
    assert_ne!(node.as_str(), "first");
    let inside = format!("t/{node}/frame");
    assert_eq!(run(&mut editor, &mut worker), [inside.as_str()]);

    tell(&mut editor, &mut worker, &[Command::Leave]);
    select(&mut editor, on(1))?;
    rename(&mut editor, &mut worker, "t")?;
    let card = editor
        .document()
        .nodes[1]
        .id
        .clone();
    assert_ne!(card.as_str(), "t");
    let renamed = format!("{card}/{node}/frame");
    assert_eq!(run(&mut editor, &mut worker), [renamed]);
    tell(&mut editor, &mut worker, &[Command::Undo]);
    assert_eq!(run(&mut editor, &mut worker), [inside]);
    Ok(())
}

#[test]
fn the_card_of_a_group_stands_faulty_where_a_node_in_it_does_and_says_which() -> Result {
    let mut wrong = file(json!({}));
    wrong["groups"]["trim"]["nodes"][1]["args"]["n"] = json!("x");
    let (editor, _) = opened(wrong)?;
    assert_eq!(
        stand(&editor)[..2],
        [
            ("a", Status::Checked),
            ("t", Status::Faulty)
        ]
    );
    let says = |editor: &Editor| {
        let wrong = &editor.shown().cards[1].wrong;
        wrong
            .clone()
            .unwrap_or_default()
    };
    assert!(
        says(&editor).starts_with("in `first`: "),
        "{}",
        says(&editor)
    );

    let mut fed = file(json!({}));
    fed["nodes"][0]["args"]["rows"] = json!("x");
    let (editor, _) = opened(fed)?;
    assert_eq!(says(&editor), "reads 'a/frame', which is faulty");
    Ok(())
}

#[test]
fn the_card_of_a_group_ran_if_a_node_inside_it_did() -> Result {
    let (mut editor, mut worker) = opened(file(json!({ "keep": ["c/frame"] })))?;
    assert_eq!(run(&mut editor, &mut worker), ["c/frame"]);
    let ran = |ids: [&'static str; 3]| ids.map(|id| (id, Status::Ran));
    assert_eq!(stand(&editor), ran(["a", "t", "c"]));
    press(&mut editor, &[on(1), on(1)]);
    assert_eq!(stand(&editor), ran(["in", "first", "out"]));
    Ok(())
}

#[test]
fn a_node_stopped_inside_a_group_is_left_out_of_a_run_with_all_that_reads_the_card_of_it() -> Result
{
    let keep = json!(["a/frame", "t/out", "c/frame"]);
    let (mut editor, mut worker) = inside(json!({ "keep": keep }))?;
    assert_eq!(
        run(&mut editor, &mut worker),
        ["a/frame", "c/frame", "t/out"]
    );
    after(&mut editor, |window| {
        window.simulate(shift());
        drag(window, under(on(1)), &[], true);
        Ok(())
    })?;
    tell(&mut editor, &mut worker, &[Command::StopHere]);
    assert_eq!(run(&mut editor, &mut worker), ["a/frame"]);
    Ok(())
}

#[test]
fn a_card_that_a_stop_leaves_out_has_a_quiet_square() -> Result {
    let (mut editor, mut worker) = inside(json!({}))?;
    let stop = |editor: &mut Editor, worker: &mut Worker, at| {
        after(editor, |window| {
            window.simulate(shift());
            drag(window, at, &[], true);
            Ok(())
        })?;
        tell(editor, worker, &[Command::StopHere]);
        Ok::<_, Box<dyn std::error::Error>>(())
    };
    // a point of the rim of the square of each card, inside its edge
    let rims = |editor: &Editor| {
        let shot = shot(&mut simulator(editor.view()), &light(), "gui-stopped")?;
        Ok::<_, Box<dyn std::error::Error>>([0.0, 1.0, 2.0].map(|nth| {
            let (x, y) = control((20.0 + 200.0 * nth, 20.0 + BAR), 1);
            shot.at(x - S / 2.0 + 3.0, y)
        }))
    };
    let (filled, quiet) = (
        LIGHT.primary.color,
        LIGHT
            .secondary
            .container,
    );
    stop(&mut editor, &mut worker, under(on(1)))?;
    tell(&mut editor, &mut worker, &[Command::Leave]);
    let [a, t, c] = rims(&editor)?;
    assert!(!is_alike(a, filled) && !is_alike(a, quiet));
    assert!(is_alike(t, quiet) && is_alike(c, quiet));

    stop(&mut editor, &mut worker, on(0))?;
    let [a, t, c] = rims(&editor)?;
    assert!(is_alike(a, filled));
    assert!(is_alike(t, quiet) && is_alike(c, quiet));
    Ok(())
}

#[test]
fn a_group_no_card_stands_for_is_shown_from_the_sidebar_and_no_worker_tells_of_its_nodes() -> Result
{
    let (mut editor, _) = opened(file(json!({})))?;
    editor.update(Message::Command(Command::Names));
    after(&mut editor, |window| {
        window.click("trim")?;
        window.click("trim")?;
        Ok(())
    })?;
    assert_eq!(*editor.canvas(), Canvas::Group("trim".into()));
    let unknown = [
        ("in", Status::Unknown),
        ("first", Status::Unknown),
        ("out", Status::Unknown),
    ];
    assert_eq!(stand(&editor), unknown);
    let cards = &editor.shown().cards;
    assert!(
        cards
            .values()
            .all(|card| card
                .outputs
                .iter()
                .all(|output| output
                    .path
                    .is_none()))
    );
    assert!(
        simulator(editor.view())
            .find("trim")
            .is_ok()
    );
    assert!(!editor.takes(Command::Keep));
    Ok(())
}

#[test]
fn inside_a_group_the_menu_offers_its_ends_and_what_is_picked_is_added_to_the_group() -> Result {
    let (mut editor, _) = inside(json!({}))?;
    right(&mut editor, under((300.0, 420.0 + BAR)))?;
    let told = after(&mut editor, |window| {
        // the ends come first in the list of the groups, the sixth list
        for _ in 0..6 {
            window.tap_key(Named::ArrowDown);
        }
        window.tap_key(Named::ArrowRight);
        shot(window, &light(), "gui-group-menu")?;
        window.tap_key(Named::Enter);
        Ok(())
    })?;
    assert!(!told.is_empty());
    let nodes = &editor
        .document()
        .groups["trim"]
        .nodes;
    let last = nodes
        .last()
        .ok_or("the group has nodes")?;
    assert_eq!(
        (last.id.as_str(), last.block.as_str()),
        ("input_1", "input")
    );
    assert_eq!(last.ui, json!({ "x": 300, "y": 420 }));
    Ok(())
}

/// Returns the editor of the file whose card `t` is of the group `own.trim` a plugin brings, its
/// canvas showing that group, and the file.
fn brought() -> Result<(Editor, Arc<Document>)> {
    let mut fields = file(json!({}));
    let group = serde_json::from_value(fields["groups"]["trim"].take())?;
    fields["nodes"][1]["block"] = json!("own.trim");
    fields["groups"] = json!({});
    let document = document(fields)?;
    let (mut known, _) = told(&document)?;
    known
        .groups
        .insert("own.trim".to_owned(), group);
    let (mut editor, _) = Editor::open(document, None, Vec::new());
    let document = Arc::clone(editor.document());
    editor.update(Message::Command(Command::Names));
    editor.update(Message::View(View::default()));
    editor.update(Message::Told(Ok(Answer::Known(known))));
    press(&mut editor, &[on(1), on(1)]);
    editor.update(Message::View(View::default()));
    Ok((editor, document))
}

#[test]
fn a_group_a_plugin_brings_is_shown_under_its_card_and_no_edit_changes_it() -> Result {
    let (mut editor, document) = brought()?;
    assert_eq!(*editor.canvas(), Canvas::Inside("t".into()));
    assert_eq!(editor.shown().list, List::Library("own.trim".into()));
    assert_eq!(stand(&editor).len(), 3);
    let (x, y) = under(on(1));
    dragged(&mut editor, (x, y), (x, y + 100.0));
    assert!(Arc::ptr_eq(&document, editor.document()));
    let mut window = simulator(editor.view());
    window.find("the group `own.trim` of a plugin is not the file's to change")?;
    Ok(())
}

#[test]
fn in_a_plugins_group_copy_is_offered_and_no_command_that_changes_the_group() -> Result {
    let (mut editor, _) = brought()?;
    // with nothing selected the menu would be empty, and is not opened
    let beside = under((300.0, 420.0 + BAR));
    right(&mut editor, beside)?;
    after(&mut editor, |window| {
        assert_eq!(window.tap_key(Named::Enter), event::Status::Ignored);
        Ok(())
    })?;
    // the places of the square and of the arrow of a tile are empty
    let tile = under((220.0, 20.0 + BAR));
    for nth in [1, 2] {
        press(&mut editor, &[control(tile, nth)]);
        assert!(!says(
            &editor,
            "the group `own.trim` of a plugin is not the file's to change"
        ));
    }
    editor.update(Message::Command(Command::SelectAll));
    for command in [
        Command::Copy,
        Command::Keep,
        Command::Leave,
    ] {
        assert!(editor.takes(command), "{command:?}");
    }
    let changing = [
        Command::Delete,
        Command::Group,
        Command::Ungroup,
        Command::OpenClose,
        Command::StopHere,
        Command::Cut,
    ];
    for command in changing {
        assert!(!editor.takes(command), "{command:?}");
    }
    // the blocks would come first: the first list is that of the clipboard, and Copy its first line
    right(&mut editor, beside)?;
    let mut window = simulator(editor.view());
    for key in [
        Named::ArrowDown,
        Named::ArrowRight,
        Named::Enter,
    ] {
        window.tap_key(key);
    }
    let told: Vec<_> = window
        .into_messages()
        .collect();
    let deeds: Vec<_> = told
        .into_iter()
        .flat_map(|message| editor.update(message))
        .collect();
    assert_eq!(deeds, [Deed::Stamp(false)]);
    editor.update(Message::Clipboard(clipboard::Message::Copy(
        "now".to_owned(),
        false,
    )));
    let copied = &editor
        .clipboard()
        .entries[0]
        .fragment;
    assert_eq!(copied.nodes.len(), 3);
    // what was copied cannot be pasted there
    assert!(!editor.takes(Command::Paste));
    Ok(())
}

#[test]
fn the_nodes_of_a_group_a_plugin_brings_have_places_too_so_ungrouped_they_lie_where_the_card_lay()
-> Result {
    let mut fields = file(json!({}));
    let mut group = fields["groups"]["trim"].take();
    for node in group["nodes"]
        .as_array_mut()
        .into_iter()
        .flatten()
    {
        node["ui"] = Value::Null;
    }
    fields["nodes"][1]["block"] = json!("own.trim");
    fields["groups"] = json!({});
    let document = document(fields)?;
    let (mut known, _) = told(&document)?;
    known
        .groups
        .insert("own.trim".to_owned(), serde_json::from_value(group)?);
    let (mut editor, _) = Editor::open(document, None, Vec::new());
    editor.update(Message::Command(Command::Names));
    editor.update(Message::View(View::default()));
    editor.update(Message::Told(Ok(Answer::Known(known))));
    after(&mut editor, |window| {
        window.simulate(shift());
        drag(window, on(1), &[], true);
        Ok(())
    })?;
    editor.update(Message::Command(Command::Ungroup));
    let node = &editor
        .document()
        .nodes[1];
    assert_eq!((node.id.as_str(), &node.ui), ("first", &lies(1)));
    Ok(())
}
