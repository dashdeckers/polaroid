//! The editor: a file opened, what a worker told of it, and the window drawn.

use std::path::PathBuf;
use std::sync::Arc;

use iced::{Event, Point, mouse};
use polaroid_core::Document;
use polaroid_edit::{Around, Edit, List, Place, Root, Spot, apply};
use polaroid_gui::theme::{ring, tile};
use polaroid_gui::{Command, Editor, Message, Status};
use polaroid_iced::View;
use polaroid_iced::theme::{LIGHT, control, light, spacing};
use polaroid_work::{Ask, Worker};
use polars::VERSION;
use serde_json::{Value, json};

use crate::iced_tests::kit::{WINDOW, drag, focused, is_alike, shot, simulator};
use crate::mode::{click, says, then};
use crate::run::{self, ran};
use crate::{BAR, Result, after, answered, document, limit, opened, questions, rows, shown};

/// Returns the edit that puts `value` at `at` of the node that stands at `node` of the file.
fn put(
    node: usize,
    at: &str,
    value: Value,
) -> Message {
    let spot = Spot {
        list: List::File,
        at: node,
    };
    let place = Place {
        root: Root::Node(spot),
        at: at.into(),
    };
    Message::Edit(Edit::Put(place, Some(value)))
}

/// Returns whether the top edge of the tile at `x` and `y` is ringed as `status` in what is drawn.
fn is_ringed(
    editor: &Editor,
    (x, y): (f32, f32),
    status: Status,
    name: &str,
) -> Result<bool> {
    let mut simulator = simulator(editor.view());
    let shot = shot(&mut simulator, &light(), name)?;
    let ring = ring(status, &LIGHT).ok_or("the status has a ring")?;
    let (x, y) = edge(x, y);
    Ok(is_alike(shot.at(x, y), ring))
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

/// Returns the point of the window in the middle of the top edge of a tile that its node's `ui`
/// puts at `x` and `y`.
fn edge(
    x: f32,
    y: f32,
) -> (f32, f32) {
    (x + tile::SIZE.width / 2.0, y + BAR + 1.0)
}

/// Returns the check of `document` at `revision` as an editor asks it.
fn checked(
    revision: u64,
    document: &Arc<Document>,
) -> Ask {
    Ask::Check {
        revision,
        document: Arc::clone(document),
    }
}

#[test]
fn an_editor_first_asks_what_surrounds_the_file_and_then_for_a_check_of_it() -> Result {
    let document = document(file())?;
    let path = PathBuf::from("/data/pipeline.json");
    let allow = vec!["utils".to_owned()];
    let (_, deeds) = Editor::open(Arc::clone(&document), Some(path.clone()), allow.clone());
    let open = Ask::Open {
        file: Some(path),
        allow,
    };
    let check = checked(0, &document);
    assert_eq!(questions(deeds), [open, check]);
    Ok(())
}

#[test]
fn a_tile_says_the_block_and_the_id_of_its_node() -> Result {
    let (editor, _) = opened(file())?;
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
    let (editor, _) = opened(file())?;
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
fn no_card_is_ringed_before_a_check_came_and_a_check_of_an_older_file_rings_until_the_newest()
-> Result {
    let (mut editor, deeds) = Editor::open(document(file())?, None, Vec::new());
    editor.update(Message::Command(Command::Names));
    editor.update(Message::View(View::default()));
    assert!(!is_ringed(
        &editor,
        (20.0, 20.0),
        Status::Checked,
        "gui-unchecked"
    )?);

    let mut worker = Worker::new(polaroid_builtins::blocks(), Err("no user".to_owned()));
    answered(&mut editor, &mut worker, questions(deeds));
    // the faulty limit is mended, and stays ringed as faulty until the worker has answered
    let asks = questions(editor.update(put(1, "/args/n", json!(2))));
    assert!(is_ringed(
        &editor,
        (300.0, 20.0),
        Status::Faulty,
        "gui-older"
    )?);
    answered(&mut editor, &mut worker, asks);
    assert!(is_ringed(
        &editor,
        (300.0, 20.0),
        Status::Checked,
        "gui-newest"
    )?);
    Ok(())
}

#[test]
fn an_edit_that_a_check_reads_is_followed_by_a_check_of_the_file_as_it_stands() -> Result {
    let (mut editor, _) = opened(file())?;
    let asks = questions(editor.update(put(1, "/args/n", json!(2))));
    let check = checked(1, editor.document());
    assert_eq!(asks, [check]);
    assert_eq!(
        editor
            .document()
            .nodes[1]
            .args,
        json!({ "n": 2 })
    );
    Ok(())
}

#[test]
fn an_edit_that_comes_while_a_check_is_out_is_checked_at_once_and_no_file_twice() -> Result {
    let (mut editor, mut worker) = opened(file())?;
    for (revision, rows) in [(1, 2), (2, 3), (3, 4)] {
        let asks = questions(editor.update(put(1, "/args/n", json!(rows))));
        assert_eq!(
            asks,
            [checked(
                revision,
                editor.document()
            )]
        );
    }
    // while the newest is out, what is no edit asks for no other, and neither does its answer
    assert_eq!(editor.update(Message::Pressed), []);
    let newest = checked(3, editor.document());
    assert_eq!(then(&mut editor, &mut worker, vec![newest]), []);
    assert_eq!(editor.update(Message::Pressed), []);
    Ok(())
}

#[test]
fn a_step_back_or_forward_while_a_check_is_out_ends_it_too() -> Result {
    let (mut editor, mut worker) = opened(file())?;
    let (undo, redo) = (
        Message::Command(Command::Undo),
        Message::Command(Command::Redo),
    );
    // the check held is of the file that the step back brings, and that of the edit is out
    editor.update(put(1, "/args/n", json!(2)));
    let asks = questions(editor.update(undo.clone()));
    assert_eq!(asks, [checked(0, editor.document())]);
    let asks = questions(editor.update(redo));
    assert_eq!(asks, [checked(1, editor.document())]);
    // once it is answered, the one held is of the file that the step back leaves
    assert_eq!(then(&mut editor, &mut worker, asks), []);
    let asks = questions(editor.update(undo));
    assert_eq!(asks, [checked(0, editor.document())]);
    Ok(())
}

#[test]
fn a_tile_dragged_is_put_where_it_was_let_go_in_whole_numbers_and_nothing_is_asked() -> Result {
    let (mut editor, _) = opened(file())?;
    let before = Arc::clone(editor.document());
    let mut simulator = simulator(editor.view());
    drag(
        &mut simulator,
        (60.0, 60.0 + BAR),
        &[
            (100.0, 90.0 + BAR),
            (160.4, 110.7 + BAR),
        ],
        true,
    );
    let moved: Vec<Message> = simulator
        .into_messages()
        .collect();
    let [selected, moved] =
        <[Message; 2]>::try_from(moved).map_err(|_| "a drag tells a selection and one edit")?;
    assert!(matches!(selected, Message::Selected(_)));

    assert_eq!(editor.update(moved), []);
    let after = editor.document();
    assert_eq!(after.nodes[0].ui, json!({ "x": 120, "y": 71 }));
    assert_eq!(after.nodes[1..], before.nodes[1..]);
    Ok(())
}

#[test]
fn an_edit_that_is_refused_is_said_at_the_foot_and_leaves_the_file_as_it_was() -> Result {
    let (mut editor, _) = opened(file())?;
    let before = Arc::clone(editor.document());
    let spot = Spot {
        list: List::File,
        at: 0,
    };
    let twice = Edit::RenameNode(spot, "bad".into());
    let why = apply(&before, &Around::default(), &twice)
        .err()
        .ok_or("a second node of an id is refused")?;

    assert_eq!(editor.update(Message::Edit(twice)), []);
    assert!(Arc::ptr_eq(editor.document(), &before));
    let mut simulator = simulator(editor.view());
    simulator.find(format!("{why}\nRun writes nothing while `bad` is faulty."))?;
    Ok(())
}

#[test]
fn the_foot_says_each_kind_of_thing_on_a_line_of_its_own_and_none_hides_another() -> Result {
    let twice = json!({ "nodes": [rows("a", json!({})), rows("a", json!({ "x": 400 }))] });
    let (mut editor, _) = opened(twice)?;
    editor.update(Message::Saved(Err("the disk is full".to_owned())));
    editor.update(Message::Told(Err("the worker has ended".to_owned())));
    let foot = editor
        .shown()
        .foot
        .as_deref()
        .ok_or("the file has a fault")?;
    let lines = [
        "the disk is full",
        "the worker has ended",
        foot,
    ]
    .join("\n");
    simulator(editor.view()).find(lines)?;
    Ok(())
}

#[test]
fn what_is_wrong_with_a_node_is_said_while_the_cursor_rests_on_its_tile() -> Result {
    let (editor, _) = opened(file())?;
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
    let position = Point::new(350.0, 80.0 + BAR);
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
    let (editor, _) = opened(twice())?;
    let foot = shown(twice())?
        .foot
        .ok_or("the file has a fault")?;
    let mut simulator = simulator(editor.view());
    simulator.find(foot.as_str())?;
    Ok(())
}

#[test]
fn what_lies_over_the_cards_at_the_foot_has_a_ground_of_its_own() -> Result {
    // the first tile lies under what is said, and the second under the glass
    let (mut editor, _) = opened(json!({ "nodes": [
        rows("b", json!({ "x": 20, "y": 20, "open": true })),
        rows("a", json!({ "x": 60, "y": 440 })),
        rows("a", json!({ "x": 620, "y": 440 })),
    ] }))?;
    let foot = editor
        .shown()
        .foot
        .clone()
        .ok_or("the file has a fault")?;
    let mut simulator = simulator(editor.view());
    let said = simulator
        .find(foot.as_str())?
        .bounds();
    let shot = shot(&mut simulator, &light(), "gui-foot")?;
    drop(simulator);
    // just over the words, from their first to their last, and beside the lens in its button
    let over = |x: u16| {
        is_alike(
            shot.at(said.x + f32::from(x), said.y - 2.0),
            LIGHT.surface_container_low,
        )
    };
    assert!((0..said.width as u16).all(over));
    let glass = WINDOW.height - spacing::S - control::M / 2.0;
    let rim = shot.at(WINDOW.width - spacing::S - control::M + 9.0, glass);
    assert!(is_alike(
        rim,
        LIGHT
            .secondary
            .container
    ));
    // a drag that begins on what is said takes the focus from a field, and no tile along
    let before = Arc::clone(editor.document());
    let at = (said.center().x, said.center().y);
    after(&mut editor, |simulator| {
        simulator.click("b")?;
        assert_eq!(focused(simulator), 1);
        drag(simulator, at, &[(at.0, at.1 - 100.0)], true);
        assert_eq!(focused(simulator), 0);
        Ok(())
    })?;
    assert!(Arc::ptr_eq(editor.document(), &before));
    Ok(())
}

#[test]
fn a_file_for_another_polars_is_taken_for_this_one_by_a_button_at_the_foot() -> Result {
    let old = json!({ "polars": "0.20.0", "nodes": [rows("a", json!({}))] });
    let old = Arc::new(serde_json::from_value(old)?);
    let (mut editor, deeds) = Editor::open(old, None, Vec::new());
    let mut worker = Worker::new(polaroid_builtins::blocks(), Err("no user".to_owned()));
    answered(&mut editor, &mut worker, questions(deeds));
    assert!(
        editor
            .shown()
            .foot
            .is_some()
    );

    let label = format!("Take it for Polars {VERSION}");
    let asks = click(&mut editor, &label)?;
    assert_eq!(
        editor
            .document()
            .polars,
        VERSION
    );
    answered(&mut editor, &mut worker, asks);
    assert_eq!(editor.shown().foot, None);
    assert!(!says(&editor, &label));

    editor.update(Message::Command(Command::Undo));
    assert_eq!(
        editor
            .document()
            .polars,
        "0.20.0"
    );
    assert!(says(&editor, &label));
    Ok(())
}

#[test]
fn a_kept_frame_of_no_node_is_let_go_of_by_a_button_at_the_foot() -> Result {
    let keep = [
        "a/frame", "zz/frame", "yy/frame",
    ];
    let file = json!({ "nodes": [rows("a", json!({}))], "keep": keep });
    let (mut editor, mut worker) = opened(file)?;
    for label in [
        "Let go of zz/frame",
        "Let go of yy/frame",
    ] {
        assert!(
            editor
                .shown()
                .foot
                .is_some()
        );
        let asks = click(&mut editor, label)?;
        answered(&mut editor, &mut worker, asks);
    }
    let kept: Vec<_> = editor
        .document()
        .keep
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(kept, ["a/frame"]);
    assert_eq!(editor.shown().mend, None);
    assert_eq!(editor.shown().foot, None);
    Ok(())
}

#[test]
fn a_worker_that_is_lost_is_said_at_the_foot_of_the_window_and_the_cards_stay() -> Result {
    let (mut editor, _) = opened(file())?;
    editor.update(Message::Told(Err("the worker has ended".to_owned())));
    let mut simulator = simulator(editor.view());
    simulator.find("the worker has ended\nRun writes nothing while `bad` is faulty.")?;
    simulator.find("sound")?;
    Ok(())
}

#[test]
fn what_was_run_is_let_go_of_with_a_worker_that_is_lost_and_the_foot_says_so() -> Result {
    let why = "the worker has ended";
    let (mut editor, mut worker) = ran(run::file())?;
    let mut asks = run::run(&mut editor)?;
    assert!(editor.holds() && says(&editor, "Stop"));

    // nothing is asked by itself, as a worker that cannot be started is lost again
    assert_eq!(editor.update(Message::Told(Err(why.to_owned()))), []);
    assert!(!editor.holds());
    for text in ["Run", "sound", why] {
        assert!(says(&editor, text), "{text}");
    }

    asks.insert(0, editor.opens());
    answered(&mut editor, &mut worker, asks);
    assert!(editor.holds() && !says(&editor, why));
    Ok(())
}

#[test]
fn a_press_on_check_asks_anew_for_a_check_that_went_with_a_worker_that_is_lost() -> Result {
    let why = "the worker has ended";
    let (mut editor, mut worker) = opened(run::file())?;
    let check = questions(editor.update(put(1, "/args/n", json!(1))));
    assert_eq!(check, [checked(1, editor.document())]);

    // nothing is asked by itself, as a worker that cannot be started is lost again
    assert_eq!(editor.update(Message::Told(Err(why.to_owned()))), []);
    assert!(says(&editor, why));

    let asks = click(&mut editor, "Check")?;
    assert_eq!(asks, check);
    assert!(!says(&editor, why));
    assert_eq!(click(&mut editor, "Check")?, []);
    answered(&mut editor, &mut worker, asks);
    assert!(says(&editor, "Run"));
    Ok(())
}
