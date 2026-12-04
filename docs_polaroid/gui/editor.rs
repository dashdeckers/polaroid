//! The editor: a file opened, what a worker told of it, and the window drawn.

use std::path::PathBuf;
use std::sync::Arc;

use iced::{Event, Point, mouse};
use polaroid_gui::theme::{ring, tile};
use polaroid_gui::{Editor, Message, Status};
use polaroid_iced::theme::{LIGHT, light};
use polaroid_work::{Answer, Ask, Worker};
use serde_json::{Value, json};

use crate::iced_tests::kit::{is_alike, shot, simulator};
use crate::{Result, document, limit, rows, shown, told};

/// Returns the editor of the file `fields`, told what a worker over the built-in blocks answers.
fn opened(fields: Value) -> Result<Editor> {
    let (mut editor, asks) = Editor::open(document(fields)?, None, Vec::new());
    let mut worker = Worker::new(polaroid_builtins::blocks(), Err("no user".to_owned()));
    for ask in asks {
        worker.answer(ask, &mut |answer| editor.update(Message::Told(Ok(answer))));
    }
    Ok(editor)
}

/// Returns a table at the corner, a limit of it that is faulty, and a limit that waits.
fn file() -> Value {
    json!({ "nodes": [
        rows("sound", json!({ "x": 20, "y": 20 })),
        { "id": "bad", "block": "limit", "inputs": ["sound/frame"], "args": { "n": "many" },
          "ui": { "x": 300, "y": 20 } },
        limit("a_node_with_a_very_long_id_of_its_own", json!(null), json!({ "x": 20, "y": 200 })),
    ] })
}

/// Returns the point in the middle of the top edge of a tile whose corner is at `x` and `y`.
fn edge(
    x: f32,
    y: f32,
) -> (f32, f32) {
    (x + tile::SIZE.width / 2.0, y + 1.0)
}

#[test]
fn an_editor_first_asks_what_surrounds_the_file_and_then_for_a_check_of_it() -> Result {
    let document = document(file())?;
    let path = PathBuf::from("/data/pipeline.json");
    let allow = vec!["utils".to_owned()];
    let (_, asks) = Editor::open(Arc::clone(&document), Some(path.clone()), allow.clone());
    let open = Ask::Open {
        file: Some(path),
        allow,
    };
    let check = Ask::Check {
        revision: 0,
        document,
        shown: Vec::new(),
    };
    assert_eq!(asks, [open, check]);
    Ok(())
}

#[test]
fn a_tile_says_the_block_and_the_id_of_its_node() -> Result {
    let editor = opened(file())?;
    let mut simulator = simulator(editor.view());
    for said in [
        "table",
        "sound",
        "limit",
        "bad",
        "a_node_with_a_very_long_id_of_its_own",
    ] {
        simulator.find(said)?;
    }
    Ok(())
}

#[test]
fn a_card_is_ringed_pale_green_where_its_node_is_checked_and_pale_red_where_it_is_faulty() -> Result
{
    let editor = opened(file())?;
    let mut simulator = simulator(editor.view());
    let shot = shot(&mut simulator, &light(), "gui-rings")?;
    let rings = [
        Status::Checked,
        Status::Faulty,
    ]
    .map(|status| ring(status, &LIGHT));
    let ringed = |(x, y): (f32, f32)| {
        rings
            .iter()
            .flatten()
            .position(|ring| is_alike(shot.at(x, y), *ring))
    };
    assert_eq!(ringed(edge(20.0, 20.0)), Some(0));
    assert_eq!(ringed(edge(300.0, 20.0)), Some(1));
    // a node that waits for a wire has no ring
    assert_eq!(ringed(edge(20.0, 200.0)), None);
    Ok(())
}

#[test]
fn before_a_check_came_and_after_one_of_another_revision_no_card_is_ringed() -> Result {
    let document = document(file())?;
    let (mut editor, _) = Editor::open(Arc::clone(&document), None, Vec::new());
    let (_, mut check) = told(&document)?;
    check.revision = 3;
    editor.update(Message::Told(Ok(Answer::Checked(check))));

    let mut simulator = simulator(editor.view());
    let shot = shot(&mut simulator, &light(), "gui-unchecked")?;
    let (x, y) = edge(20.0, 20.0);
    let checked = ring(Status::Checked, &LIGHT).ok_or("a checked node has a ring")?;
    assert!(!is_alike(shot.at(x, y), checked));
    Ok(())
}

#[test]
fn what_is_wrong_with_a_node_is_said_while_the_cursor_rests_on_its_tile() -> Result {
    let editor = opened(file())?;
    let shown = shown(file())?;
    let wrong = shown
        .cards
        .values()
        .find_map(|card| {
            card.wrong
                .as_deref()
                .filter(|_| card.status == Status::Faulty)
        })
        .ok_or("the faulty node says what is wrong")?;
    let mut simulator = simulator(editor.view());
    assert!(
        simulator
            .find(wrong)
            .is_err()
    );
    let position = Point::new(350.0, 80.0);
    simulator.point_at(position);
    simulator.simulate([Event::Mouse(
        mouse::Event::CursorMoved { position },
    )]);
    simulator.find(wrong)?;
    Ok(())
}

#[test]
fn the_fault_of_a_file_refused_as_a_whole_is_said_at_the_foot_of_the_window() -> Result {
    let twice = || json!({ "nodes": [rows("a", json!({})), rows("a", json!({ "x": 400 }))] });
    let editor = opened(twice())?;
    let foot = shown(twice())?
        .foot
        .ok_or("the file has a fault")?;
    let mut simulator = simulator(editor.view());
    simulator.find(foot.as_str())?;
    Ok(())
}

#[test]
fn a_worker_that_is_lost_is_said_at_the_foot_of_the_window_and_the_cards_stay() -> Result {
    let mut editor = opened(file())?;
    editor.update(Message::Told(Err("the worker has ended".to_owned())));
    let mut simulator = simulator(editor.view());
    simulator.find("the worker has ended")?;
    simulator.find("sound")?;
    Ok(())
}
