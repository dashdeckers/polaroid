//! The modes: what Live and Delay collect by themselves, and what Stop and Clear end.

use std::collections::VecDeque;
use std::time::Duration;

use polaroid_edit::List;
use polaroid_gui::toolbar::bytes;
use polaroid_gui::{Command, Deed, Editor, Keys, Message, Mode, Status};
use polaroid_iced::theme::light;
use polaroid_work::{Answer, Ask, Worker};
use serde_json::json;

use crate::iced_tests::kit::{shot, simulator};
use crate::run::{file, ran, run, table};
use crate::{Result, after, answered, document, opened, questions};

/// Clicks what reads `label` in the window of `editor`, and returns what it asks then.
pub(crate) fn click(
    editor: &mut Editor,
    label: &str,
) -> Result<Vec<Ask>> {
    after(editor, |simulator| {
        simulator.click(label)?;
        Ok(())
    })
}

/// Checks whether the window of `editor` reads `text` somewhere.
pub(crate) fn says(
    editor: &Editor,
    text: &str,
) -> bool {
    simulator(editor.view())
        .find(text)
        .is_ok()
}

/// Returns the frames that each collect among `asks` is of; no writer is asked by these files.
pub(crate) fn collects(asks: &[Ask]) -> Vec<Vec<String>> {
    let frames = |ask: &Ask| match ask {
        Ask::Collect { frames, .. } => Some(
            frames
                .iter()
                .map(|want| {
                    want.frame
                        .to_string()
                })
                .collect(),
        ),
        _ => None,
    };
    asks.iter()
        .filter_map(frames)
        .collect()
}

/// Makes the edit of the limit of `file()` that takes this many rows, and returns what is asked.
pub(crate) fn take(
    editor: &mut Editor,
    rows: u64,
) -> Vec<Ask> {
    let key = Keys::new(editor.document()).of(&List::File)[1];
    let few = editor.shown().cards[&key].put("/args/n", Some(json!(rows)));
    questions(editor.update(Message::Edit(few)))
}

/// Has `worker` answer `asks` alone, and returns what `editor` asks on the answers.
pub(crate) fn then(
    editor: &mut Editor,
    worker: &mut Worker,
    asks: Vec<Ask>,
) -> Vec<Ask> {
    let mut next = Vec::new();
    for ask in asks {
        next.extend(questions(
            editor.update(Message::Told(Ok(worker.answer(ask)))),
        ));
    }
    next
}

#[test]
fn an_editor_starts_in_manual_and_collects_nothing_by_itself() -> Result {
    let (mut editor, deeds) = Editor::open(document(file())?, None, Vec::new());
    let mut worker = Worker::new(polaroid_builtins::blocks(), Err("no user".to_owned()));
    let mut asks = VecDeque::from(questions(deeds));
    while let Some(ask) = asks.pop_front() {
        assert!(!matches!(ask, Ask::Collect { .. }));
        asks.extend(then(&mut editor, &mut worker, vec![ask]));
    }
    assert_eq!(editor.waits(), None);
    assert!(says(&editor, "Run"));
    Ok(())
}

#[test]
fn choosing_live_collects_the_kept_frames_that_open_cards_show() -> Result {
    let (mut editor, mut worker) = opened(file())?;
    // the limit is kept too, and is a tile
    let asks = click(&mut editor, "Live")?;
    assert_eq!(collects(&asks), [["sound/frame"]]);
    answered(&mut editor, &mut worker, asks);
    assert!(!says(&editor, "Run") && !says(&editor, "Stop"));
    Ok(())
}

#[test]
fn in_live_an_edit_is_collected_once_its_check_came_and_nothing_twice() -> Result {
    let (mut editor, mut worker) = opened(file())?;
    let asks = click(&mut editor, "Live")?;
    answered(&mut editor, &mut worker, asks);

    let check = take(&mut editor, 1);
    assert_eq!(collects(&check), Vec::<Vec<String>>::new());
    let collect = then(&mut editor, &mut worker, check);
    assert_eq!(collects(&collect), [["sound/frame"]]);
    answered(&mut editor, &mut worker, collect);
    // a card that is moved shows what it showed
    let key = Keys::new(editor.document()).of(&List::File)[1];
    let moved = editor.shown().cards[&key].put("/ui/y", Some(json!(400)));
    assert_eq!(editor.update(Message::Edit(moved)), []);
    Ok(())
}

#[test]
fn in_live_no_rows_are_faded_and_a_table_keeps_them_until_its_new_page_came() -> Result {
    let (mut editor, mut worker) = opened(file())?;
    let asks = click(&mut editor, "Live")?;
    answered(&mut editor, &mut worker, asks);
    let check = take(&mut editor, 1);
    // the rows are of an older file now, and newer ones come by themselves
    assert!(!table(&editor)?.is_faded);
    let collect = then(&mut editor, &mut worker, check);
    let pages = then(&mut editor, &mut worker, collect);
    assert!(matches!(pages.as_slice(), [Ask::Rows { .. }]), "{pages:?}");
    let held = &table(&editor)?.rows;
    assert!(held.is_some());
    editor.update(Message::Mode(Mode::Manual));
    take(&mut editor, 2);
    assert!(table(&editor)?.is_faded);
    Ok(())
}

#[test]
fn in_live_the_rows_below_a_stop_are_faded_once_they_are_old() -> Result {
    // the limit alone lies open, so its table is the one shown
    let mut fields = file();
    let nodes = &mut fields["nodes"];
    let (open, beside) = (nodes[0]["ui"].take(), nodes[1]["ui"].take());
    (nodes[0]["ui"], nodes[1]["ui"]) = (beside, open);
    for is_stopped in [false, true] {
        let (mut editor, mut worker) = opened(fields.clone())?;
        let asks = click(&mut editor, "Live")?;
        answered(&mut editor, &mut worker, asks);
        let is_faded = |editor: &Editor| {
            let table = editor.shown().cards[1]
                .table
                .as_ref();
            table.map(|table| (table.rows.is_some(), table.is_faded))
        };
        let stop = editor.shown().cards[0].set("/ui/stopped", is_stopped);
        let asks = questions(editor.update(Message::Edit(stop)));
        answered(&mut editor, &mut worker, asks);
        // a stop alone makes nothing old
        assert_eq!(is_faded(&editor), Some((true, false)));
        take(&mut editor, 1);
        assert_eq!(is_faded(&editor), Some((true, is_stopped)));
    }
    Ok(())
}

#[test]
fn a_collect_adds_to_what_was_collected_of_the_same_file() -> Result {
    let (mut editor, mut worker) = ran(file())?;
    let few = Keys::new(editor.document()).of(&List::File)[1];
    let stopped = editor.shown().cards[&few].set("/ui/stopped", true);
    editor.update(Message::Edit(stopped));
    let asks = run(&mut editor)?;
    assert_eq!(collects(&asks), [["sound/frame"]]);
    answered(&mut editor, &mut worker, asks);
    let stands = editor
        .shown()
        .cards
        .values()
        .map(|card| card.status);
    assert_eq!(Vec::from_iter(stands), [Status::Ran; 2]);
    // laid open, the card has its rows, which no one asked for again
    let open = editor.shown().cards[&few].put("/ui/open", Some(json!(true)));
    editor.update(Message::Edit(open));
    let table = editor.shown().cards[&few]
        .table
        .as_ref();
    assert!(table.is_some_and(|table| table.rows.is_some()));
    Ok(())
}

#[test]
fn in_live_a_card_laid_open_is_collected_though_the_file_is_as_it_was() -> Result {
    let (mut editor, mut worker) = opened(file())?;
    let asks = click(&mut editor, "Live")?;
    answered(&mut editor, &mut worker, asks);
    let key = Keys::new(editor.document()).of(&List::File)[1];
    let open = editor.shown().cards[&key].put("/ui/open", Some(json!(true)));
    let asks = questions(editor.update(Message::Edit(open)));
    assert_eq!(collects(&asks), [["sound/frame", "few/frame"]]);
    Ok(())
}

#[test]
fn in_delay_a_whole_run_is_asked_once_the_wait_for_the_newest_file_is_over() -> Result {
    let (mut editor, mut worker) = opened(file())?;
    assert_eq!(click(&mut editor, "Every 3.0s")?, []);
    let wait = Duration::from_secs(3);
    assert_eq!(editor.waits(), Some((wait, 0)));
    // an edit begins the wait again, for the file it made, once that is checked
    let check = take(&mut editor, 1);
    assert_eq!(editor.waits(), None);
    assert_eq!(then(&mut editor, &mut worker, check), []);
    assert_eq!(editor.waits(), Some((wait, 1)));
    assert_eq!(editor.update(Message::Waited(0)), []);

    let asks = questions(editor.update(Message::Waited(1)));
    assert_eq!(collects(&asks), [["sound/frame", "few/frame"]]);
    assert_eq!(editor.waits(), None);
    answered(&mut editor, &mut worker, asks);
    assert_eq!(editor.waits(), None);
    Ok(())
}

#[test]
fn delay_waits_while_a_whole_run_would_ask_for_what_was_not_collected_yet() -> Result {
    let mut fields = file();
    fields["nodes"][1]["ui"]["stopped"] = json!(true);
    let (mut editor, _) = ran(fields)?;
    click(&mut editor, "Every 3.0s")?;
    assert_eq!(editor.waits(), None);
    // all are made what the first is not: both are stopped, and then neither
    editor.update(Message::Command(Command::SelectAll));
    editor.update(Message::Command(Command::StopHere));
    assert_eq!(editor.waits(), None);
    editor.update(Message::Command(Command::StopHere));
    assert_eq!(editor.waits(), Some((Duration::from_secs(3), 0)));
    Ok(())
}

#[test]
fn stop_ends_the_collect_and_the_mode_becomes_manual_and_the_window_says_what_is_gone() -> Result {
    let (mut editor, _) = opened(file())?;
    click(&mut editor, "Live")?;
    assert_eq!(editor.update(Message::Command(Command::Stop)), [Deed::End]);
    // Manual's button is back, and nothing is collected by itself
    assert!(says(&editor, "Run"));
    assert!(says(
        &editor,
        "The Run was stopped, and what the runner held is gone."
    ));
    Ok(())
}

#[test]
fn clear_says_the_bytes_held_and_gives_them_back_and_the_mode_becomes_manual() -> Result {
    let (mut editor, mut worker) = opened(file())?;
    // greyed while nothing is held
    assert!(says(&editor, "Clear") && !says(&editor, "40 B"));
    let asks = click(&mut editor, "Live")?;
    let mut size = 0;
    for ask in asks {
        let answer = worker.answer(ask);
        if let Answer::Collected { size: held, .. } = &answer {
            size = *held;
        }
        editor.update(Message::Told(Ok(answer)));
    }
    assert!(size > 0 && says(&editor, &bytes(size)));

    assert_eq!(click(&mut editor, "Clear")?, []);
    assert!(!says(&editor, &bytes(size)) && says(&editor, "Run"));
    assert_eq!(click(&mut editor, "Clear")?, []);
    let check = take(&mut editor, 1);
    assert_eq!(then(&mut editor, &mut worker, check), []);
    assert_eq!(collects(&click(&mut editor, "Live")?), [["sound/frame"]]);
    Ok(())
}

#[test]
fn what_a_stop_or_a_clear_let_go_is_asked_again_once_live_or_delay_is_chosen_again() -> Result {
    let (mut editor, mut worker) = opened(file())?;
    click(&mut editor, "Live")?;
    editor.update(Message::Command(Command::Stop));
    let asks = click(&mut editor, "Live")?;
    assert_eq!(collects(&asks), [["sound/frame"]]);
    answered(&mut editor, &mut worker, asks);
    click(&mut editor, "Clear")?;
    assert_eq!(editor.waits(), None);
    click(&mut editor, "Every 3.0s")?;
    assert_eq!(editor.waits(), Some((Duration::from_secs(3), 0)));
    Ok(())
}

#[test]
fn while_a_collect_is_out_clear_takes_no_press() -> Result {
    let (mut editor, mut worker) = ran(file())?;
    let asks = run(&mut editor)?;
    assert!(says(&editor, "Stop"));
    assert_eq!(click(&mut editor, "Clear")?, []);
    // what the Run before it gave is held still
    answered(&mut editor, &mut worker, asks);
    assert_eq!(click(&mut editor, "Clear")?, []);
    assert!(says(&editor, "Run"));
    Ok(())
}

#[test]
fn a_pipeline_that_was_run_is_pictured() -> Result {
    let parts = json!({
        "part": ["bolt", "nut", "washer", "pin", "clip", "ring", "stud"],
        "mass": [12.5, 3.1, 0.8, 2.2, 1.4, 0.6, 9.9],
    });
    let open = json!({ "x": 190, "y": 20, "open": true, "w": 420, "h": 440 });
    let fields = json!({
        "keep": ["numbered/frame", "first/frame"],
        "nodes": [
            { "id": "parts", "block": "table", "args": { "rows": parts },
              "ui": { "x": 20, "y": 20 } },
            { "id": "numbered", "block": "with_row_index", "inputs": ["parts/frame"],
              "args": { "name": "nr", "offset": 1 }, "ui": open },
            { "id": "first", "block": "limit", "inputs": ["numbered/frame"],
              "args": { "n": 3 }, "ui": { "x": 630, "y": 20 } },
        ],
    });
    let (editor, _) = ran(fields)?;
    let mut simulator = simulator(editor.view());
    shot(&mut simulator, &light(), "gui-run")?;
    simulator.find("with_row_index")?;
    Ok(())
}

#[test]
fn bytes_are_said_in_the_unit_that_keeps_them_short() {
    let said = [
        0,
        999,
        1_000,
        225_000,
        999_600,
        1_500_000,
        2_000_000_000,
    ]
    .map(bytes);
    assert_eq!(
        said,
        [
            "0 B", "999 B", "1.00 kB", "225 kB", "1.00 MB", "1.50 MB", "2.00 GB"
        ]
    );
}
