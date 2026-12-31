//! A Run: what the button of the bar asks, how a card stands after it, and the table of a frame.

use std::collections::HashMap;
use std::sync::Arc;

use polaroid_core::{Document, Fault, FrameId, NodeId, Stage as Found};
use polaroid_edit::List;
use polaroid_gui::card::Message as OnCard;
use polaroid_gui::theme::ring;
use polaroid_gui::theme::tile::PAD;
use polaroid_gui::{
    Chosen,
    Collected,
    Command,
    Deed,
    Editor,
    Keys,
    Message,
    PAGE,
    Shown,
    Status,
    Table,
    Told,
};
use polaroid_iced::table::Asked;
use polaroid_iced::theme::{LIGHT, light};
use polaroid_work::{Answer, Ask, Head, Worker};
use serde_json::{Value, json};

use crate::iced_tests::kit::{Shot, drag, is_alike, shot, simulator};
use crate::mode::{click, says, take};
use crate::{
    OPEN,
    Result,
    SOUND,
    answered,
    at_sound,
    document,
    laid,
    limit,
    opened,
    questions,
    rows,
    told,
};

/// Returns a table that is kept and laid open, and a limit of it that is kept too, beside it.
pub(crate) fn file() -> Value {
    let (open, beside) = laid();
    json!({
        "keep": ["sound/frame", "few/frame"],
        "nodes": [rows("sound", open), limit("few", json!("sound/frame"), beside)],
    })
}

/// Returns a kept table that is laid open, a node that writes its rows, and a limit of `most` of
/// them.
pub(crate) fn written(most: Value) -> Value {
    let (open, beside) = laid();
    json!({
        "keep": ["sound/frame"],
        "nodes": [
            rows("sound", open),
            { "id": "save", "block": "write_csv", "inputs": ["sound/frame"],
              "args": { "path": "n.csv" }, "ui": { "x": 20, "y": 420 } },
            { "id": "few", "block": "limit", "inputs": ["sound/frame"],
              "args": { "n": most }, "ui": beside },
        ],
    })
}

/// Presses the button of the bar of `editor`, and returns what it asks then.
pub(crate) fn run(editor: &mut Editor) -> Result<Vec<Ask>> {
    crate::after(editor, |simulator| {
        simulator.click("Run")?;
        Ok(())
    })
}

/// Returns the editor of `fields` after a Run of it was answered, and its worker.
pub(crate) fn ran(fields: Value) -> Result<(Editor, Worker)> {
    let (mut editor, mut worker) = opened(fields)?;
    let asks = run(&mut editor)?;
    answered(&mut editor, &mut worker, asks);
    Ok((editor, worker))
}

/// Returns what the workers told of `document` once a collect of it gave `frames` and `written`.
fn collected(
    document: &Arc<Document>,
    frames: HashMap<FrameId, std::result::Result<Head, Fault>>,
    written: std::result::Result<(), Fault>,
) -> Result<Told> {
    let (known, check) = told(document)?;
    let collected = Collected {
        revision: 0,
        frames,
        writers: Vec::new(),
        written,
        size: 0,
    };
    Ok(Told {
        known: Some(known),
        check: Some(check),
        collected: Some(collected),
        ..Told::default()
    })
}

/// Returns the table of the first card of `editor`, which these files lay open.
pub(crate) fn table(editor: &Editor) -> Result<&Table> {
    let card = editor
        .shown()
        .cards
        .values()
        .next()
        .ok_or("the file has a card")?;
    Ok(card
        .table
        .as_ref()
        .ok_or("the card has a table")?)
}

#[test]
fn the_button_reads_check_until_the_newest_file_is_checked_and_then_run() -> Result {
    let (mut editor, deeds) = Editor::open(document(file())?, None, Vec::new());
    simulator(editor.view()).find("Check")?;
    let mut worker = Worker::new(polaroid_builtins::blocks(), Err("no user".to_owned()));
    answered(&mut editor, &mut worker, questions(deeds));
    simulator(editor.view()).find("Run")?;
    Ok(())
}

#[test]
fn a_run_asks_for_every_kept_frame_but_those_of_a_node_stopped_or_reading_one() -> Result {
    let frames = |fields: Value| {
        let (mut editor, _) = opened(fields)?;
        let asks = run(&mut editor)?;
        let [
            Ask::Collect {
                revision: 0,
                frames,
                writers,
                ..
            },
        ] = asks.as_slice()
        else {
            return Err(format!("a Run asked {asks:?}").into());
        };
        assert!(writers.is_empty());
        let frames: Vec<String> = frames
            .iter()
            .map(|want| {
                want.frame
                    .to_string()
            })
            .collect();
        Ok::<_, Box<dyn std::error::Error>>(frames)
    };
    assert_eq!(frames(file())?, ["sound/frame", "few/frame"]);

    let mut stopped = file();
    stopped["nodes"][1]["ui"]["stopped"] = json!(true);
    assert_eq!(frames(stopped)?, ["sound/frame"]);
    // what reads a stopped node is left out with it
    let mut above = file();
    above["nodes"][0]["ui"]["stopped"] = json!(true);
    let (mut editor, _) = opened(above)?;
    assert_eq!(run(&mut editor)?, []);
    Ok(())
}

#[test]
fn a_run_of_a_file_with_a_fault_collects_what_is_sound_and_writes_nothing_and_the_foot_names_the_node()
-> Result {
    let writers = |asks: &[Ask]| match asks {
        [Ask::Collect { writers, .. }] => Ok(writers.clone()),
        _ => Err(format!("a Run asked {asks:?}")),
    };
    let held = "Run writes nothing while `few` is faulty.";
    let (mut editor, _) = opened(written(json!(1)))?;
    assert!(!says(&editor, held));
    assert_eq!(writers(&run(&mut editor)?)?, [NodeId::from("save")]);

    let (mut editor, mut worker) = opened(written(json!("many")))?;
    assert!(says(&editor, held));
    let asks = run(&mut editor)?;
    assert_eq!(writers(&asks)?, Vec::<NodeId>::new());
    answered(&mut editor, &mut worker, asks);
    assert!(
        table(&editor)?
            .rows
            .is_some()
    );
    assert!(says(&editor, held));
    Ok(())
}

#[test]
fn a_run_with_nothing_to_collect_and_nothing_to_write_asks_nothing_and_says_so_at_the_foot()
-> Result {
    let mut fields = file();
    fields["keep"] = json!([]);
    // a writer that waits for a wire is no fault, and writes nothing
    let mut unwired = written(json!(1));
    unwired["keep"] = json!([]);
    unwired["nodes"][1]["inputs"] = json!([null]);
    let nothing = "There is nothing to run: no frame is kept and no node writes, or each is stopped, \
                   not enabled or waiting for a wire.";
    for fields in [fields.clone(), unwired] {
        let (mut editor, _) = opened(fields)?;
        assert!(!says(&editor, nothing));
        assert_eq!(run(&mut editor)?, []);
        assert!(says(&editor, nothing) && says(&editor, "Run"));
    }

    // Delay waits for nothing where nothing is to run
    let (mut editor, _) = opened(fields.clone())?;
    click(&mut editor, "Every 3.0s")?;
    assert_eq!(editor.waits(), None);
    assert_eq!(editor.update(Message::Waited(0)), []);
    assert!(!says(&editor, nothing));

    // what could not be written is said nowhere else, so a Run leaves it
    let (mut editor, _) = opened(fields)?;
    editor.update(Message::Saved(Err("the disk is full".to_owned())));
    assert_eq!(run(&mut editor)?, []);
    assert!(says(&editor, &format!("{nothing}\nthe disk is full")));
    Ok(())
}

#[test]
fn while_a_collect_is_out_the_button_reads_stop_and_then_run_again() -> Result {
    let (mut editor, mut worker) = opened(file())?;
    let asks = run(&mut editor)?;
    simulator(editor.view()).find("Stop")?;
    answered(&mut editor, &mut worker, asks);
    simulator(editor.view()).find("Run")?;
    Ok(())
}

#[test]
fn when_a_collect_comes_a_page_of_each_frame_it_gave_is_asked_from_where_the_one_held_begins()
-> Result {
    let (mut editor, mut worker) = opened(file())?;
    let mut collected = || -> Result<Vec<(String, usize)>> {
        let mut pages = Vec::new();
        // the open table asks for the rows in its own view beside, which are left unanswered here
        let asks = run(&mut editor)?
            .into_iter()
            .filter(|ask| matches!(ask, Ask::Collect { .. }));
        for ask in asks {
            pages.extend(questions(
                editor.update(Message::Told(Ok(worker.answer(ask)))),
            ));
        }
        let mut asked = Vec::new();
        for page in pages {
            let Ask::Rows { frame, from, .. } = page else {
                return Err("a collect is followed by pages alone".into());
            };
            asked.push((frame.to_string(), from));
            // the page that comes is one further down, as after a turn of the wheel
            let page = Ask::Rows {
                frame,
                from: 2,
                len: PAGE,
            };
            editor.update(Message::Told(Ok(worker.answer(page))));
        }
        asked.sort();
        Ok(asked)
    };
    let both = |from| ["few/frame", "sound/frame"].map(|frame| (frame.to_owned(), from));
    assert_eq!(collected()?, both(0));
    assert_eq!(collected()?, both(2));
    Ok(())
}

#[test]
fn a_card_whose_node_ran_is_ringed_green_and_one_that_failed_red_in_the_full_colours() -> Result {
    let (editor, _) = ran(file())?;
    let mut simulator = simulator(editor.view());
    let shot = shot(&mut simulator, &light(), "gui-ran")?;
    assert!(is_alike(
        shot.at(SOUND.0, SOUND.1 + 200.0),
        LIGHT.success.color
    ));
    assert_eq!(ring(Status::Failed, &LIGHT), Some(LIGHT.error.color));

    let document = document(file())?;
    let failed = Fault::new(Found::Plan, "no rows came");
    let frames = [(FrameId::new("sound".into(), "frame"), Err(failed))];
    let told = collected(&document, frames.into(), Ok(()))?;
    let keys = Keys::new(&document);
    let stands = |revision| {
        let shown = Shown::new(&document, &Chosen::default(), &keys, &told, revision);
        let card = shown
            .cards
            .values()
            .next()
            .ok_or("the file has a card")?;
        Ok::<_, Box<dyn std::error::Error>>((card.status, card.wrong.clone()))
    };
    assert_eq!(
        stands(0)?,
        (Status::Failed, Some("no rows came".to_owned()))
    );
    // a collect of an older file says nothing of the file shown
    assert_eq!(stands(1)?, (Status::Checked, None));
    Ok(())
}

#[test]
fn the_node_that_failed_is_ringed_red_and_a_card_whose_frame_it_kept_from_coming_names_it() -> Result
{
    let whole = json!({ "Cast": { "expr": { "Column": "s" }, "dtype": { "Literal": "Int64" },
                                  "options": "Strict" } });
    let file = json!({
        "keep": ["few/frame"],
        "nodes": [
            { "id": "texts", "block": "table", "args": { "rows": { "s": ["x"] } } },
            { "id": "whole", "block": "select", "inputs": ["texts/frame"],
              "args": { "exprs": [whole] } },
            limit("few", json!("whole/frame"), json!({})),
        ],
    });
    let (editor, _) = ran(file)?;
    let cards: Vec<_> = editor
        .shown()
        .cards
        .values()
        .map(|card| (card.status, card.wrong.clone()))
        .collect();
    let why = cards[1]
        .1
        .clone()
        .ok_or("the node says why it failed")?;
    assert_eq!(cards[0], (Status::Checked, None));
    assert_eq!(cards[1].0, Status::Failed);
    assert_eq!(cards[2], (Status::Failed, Some(format!("whole: {why}"))));
    Ok(())
}

#[test]
fn a_node_ran_if_it_gave_a_frame_if_it_wrote_or_if_one_that_ran_reads_it() -> Result {
    let document = document(written(json!(1)))?;
    let keys = Keys::new(&document);
    let stand = |told: &Told| -> Vec<Status> {
        Shown::new(&document, &Chosen::default(), &keys, told, 0)
            .cards
            .values()
            .map(|card| card.status)
            .collect()
    };
    let (ran, checked) = (Status::Ran, Status::Checked);
    // `sound` is read by `save`, which writes, and by `few`
    let wrote = |written| {
        let mut told = collected(&document, HashMap::new(), written)?;
        if let Some(collected) = &mut told.collected {
            collected.writers = vec!["save".into()];
        }
        Ok::<_, Box<dyn std::error::Error>>(told)
    };
    assert_eq!(stand(&wrote(Ok(()))?), [ran, ran, checked]);
    let unwritten = Fault::new(Found::Output, "the disk is full");
    assert_eq!(stand(&wrote(Err(unwritten))?), [checked; 3]);
    let head = Head {
        height: 1,
        columns: Default::default(),
    };
    let frames = [(FrameId::new("few".into(), "frame"), Ok(head))];
    let gave = collected(&document, frames.into(), Ok(()))?;
    assert_eq!(stand(&gave), [ran, checked, ran]);
    Ok(())
}

#[test]
fn a_taller_card_shows_more_rows_of_its_table() -> Result {
    let mut many = rows("sound", at_sound(json!({ "open": true, "h": 480 })));
    // each row is a line of the form too, so the form takes all that it is left
    many["args"]["rows"] = (0..12)
        .map(|n| json!({ "n": n }))
        .collect();
    let (editor, _) = ran(json!({ "keep": ["sound/frame"], "nodes": [many] }))?;
    let mut window = simulator(editor.view());
    // the lowest row in view lies on the lower edge of what the card holds
    let lowest = (SOUND.0 + 100.0, SOUND.1 + 480.0 - PAD - 3.0);
    drag(&mut window, lowest, &[], true);
    let pressed = window
        .into_messages()
        .find_map(|message| match message {
            Message::Card(_, OnCard::Asked(Asked::Row(row))) => Some(row),
            _ => None,
        });
    assert_eq!(pressed, Some(6));
    Ok(())
}

#[test]
fn a_kept_frame_that_ran_shows_its_rows_on_its_open_card() -> Result {
    let (editor, _) = ran(file())?;
    let table = table(&editor)?;
    assert_eq!(table.columns, [("n".to_owned(), "i64".to_owned(), true)]);
    let (count, held) = table
        .rows
        .as_ref()
        .ok_or("the table has rows")?;
    assert_eq!((*count, held.from, held.rows.height()), (3, 0, 3));
    assert!(!table.is_faded);
    Ok(())
}

#[test]
fn a_cell_shows_its_value_in_full_as_a_copy_holds_it() -> Result {
    // the card laid open is that of the limit, whose form says nothing of the number
    let drawn = |number: f64| -> Result<Shot> {
        let (open, beside) = laid();
        let cells = json!({ "n": [number] });
        let (editor, _) = ran(json!({
            "keep": ["few/frame"],
            "nodes": [
                { "id": "sound", "block": "table", "args": { "rows": cells }, "ui": beside },
                limit("few", json!("sound/frame"), open),
            ],
        }))?;
        shot(&mut simulator(editor.view()), &light(), "gui-full")
    };
    // these two differ in no digit that Polars' short form writes
    let (one, other) = (drawn(12_345_678.9)?, drawn(12_345_678.5)?);
    let differs = (0..OPEN.width as u16).any(|x| {
        (0..OPEN.height as u16).any(|y| {
            let (x, y) = (SOUND.0 + f32::from(x), SOUND.1 + f32::from(y));
            one.at(x, y) != other.at(x, y)
        })
    });
    assert!(differs);
    Ok(())
}

#[test]
fn a_column_of_numbers_is_set_to_the_right_and_decimals_are_numbers() -> Result {
    let (open, beside) = laid();
    let decimal = json!({ "Cast": {
        "expr": { "Column": "n" },
        "dtype": { "Literal": { "Decimal": [38, 2] } },
        "options": "Strict",
    } });
    let (editor, _) = opened(json!({ "nodes": [
        rows("sound", beside),
        { "id": "cast", "block": "select", "inputs": ["sound/frame"],
          "args": { "exprs": [decimal] }, "ui": open },
    ] }))?;
    let card = editor
        .shown()
        .cards
        .values()
        .nth(1)
        .ok_or("the file has two cards")?;
    let table = card
        .table
        .as_ref()
        .ok_or("the card has a table")?;
    let column = ("n".to_owned(), "decimal[38,2]".to_owned(), true);
    assert_eq!(table.columns, [column]);
    Ok(())
}

#[test]
fn an_open_card_whose_frame_is_not_kept_shows_its_columns_and_no_rows() -> Result {
    let mut fields = file();
    fields["keep"] = json!(["few/frame"]);
    // the columns are the check's, so they are shown before anything ran
    let (editor, _) = opened(fields.clone())?;
    assert_eq!(
        table(&editor)?
            .columns
            .len(),
        1
    );
    let (editor, _) = ran(fields)?;
    let table = table(&editor)?;
    assert_eq!((table.columns.len(), &table.rows), (1, &None));
    Ok(())
}

#[test]
fn the_rows_of_an_older_file_are_shown_faded_and_its_card_is_ringed_as_checked() -> Result {
    let (mut editor, mut worker) = ran(file())?;
    let key = Keys::new(editor.document()).of(&List::File)[1];
    let few = editor.shown().cards[&key].put("/args/n", Some(json!(1)));
    let asks = questions(editor.update(Message::Edit(few)));
    answered(&mut editor, &mut worker, asks);
    let table = table(&editor)?;
    assert!(table.is_faded && table.rows.is_some());
    let stands: Vec<Status> = editor
        .shown()
        .cards
        .values()
        .map(|card| card.status)
        .collect();
    assert_eq!(
        stands,
        [
            Status::Checked,
            Status::Checked
        ]
    );
    Ok(())
}

#[test]
fn the_rows_a_table_asks_for_are_asked_of_the_runner_with_half_a_page_before_and_after_them()
-> Result {
    let (mut editor, _) = ran(file())?;
    let key = Keys::new(editor.document()).of(&List::File)[0];
    let asks = questions(editor.update(Message::Card(key, OnCard::Asked(Asked::Rows(250..260)))));
    let page = Ask::Rows {
        frame: FrameId::new("sound".into(), "frame"),
        from: 250 - PAGE / 2,
        len: PAGE + 10,
    };
    assert_eq!(asks, [page]);
    // at the top of the frame nothing lies before them
    let asks = questions(editor.update(Message::Card(key, OnCard::Asked(Asked::Rows(3..9)))));
    assert!(
        matches!(asks.as_slice(), [Ask::Rows { from: 0, .. }]),
        "{asks:?}"
    );
    Ok(())
}

#[test]
fn the_cells_a_table_copies_are_asked_of_the_runner_by_the_names_of_their_columns() -> Result {
    let (mut editor, mut worker) = ran(file())?;
    let key = Keys::new(editor.document()).of(&List::File)[0];
    let copy = Asked::Copy {
        rows: 1..3,
        columns: 0..1,
    };
    let cells = Ask::Copy {
        frame: FrameId::new("sound".into(), "frame"),
        rows: 1..3,
        columns: vec!["n".to_owned()],
    };
    let asks = questions(editor.update(Message::Card(key, OnCard::Asked(copy))));
    assert_eq!(asks, std::slice::from_ref(&cells));
    // what the runner answers is the text that the program hands to the system's clipboard
    let (answer, text) = (worker.answer(cells), "n\n1\n2".to_owned());
    assert_eq!(answer, Answer::Copied(text.clone()));
    assert_eq!(editor.update(Message::Told(Ok(answer))), [Deed::Hand(text)]);
    Ok(())
}

#[test]
fn why_the_writers_of_a_run_did_not_write_is_said_at_the_foot_of_the_window() -> Result {
    let document = document(file())?;
    let unwritten = Fault::new(Found::Output, "the disk is full");
    let told = collected(&document, HashMap::new(), Err(unwritten))?;
    let keys = Keys::new(&document);
    let foot = |revision| Shown::new(&document, &Chosen::default(), &keys, &told, revision).foot;
    let why = "The Run did not finish: the disk is full";
    assert_eq!(foot(0).as_deref(), Some(why));
    assert_eq!(foot(1), None);
    Ok(())
}

#[test]
fn what_the_foot_says_of_a_run_goes_with_the_next_collect_and_once_the_file_is_changed() -> Result {
    let stopped = "The Run was stopped, and what the runner held is gone.";
    let full = "the disk is full";
    let (mut editor, mut worker) = opened(written(json!(1)))?;
    run(&mut editor)?;
    editor.update(Message::Saved(Err(full.to_owned())));
    click(&mut editor, "Stop")?;
    assert!(says(&editor, &format!("{stopped}\n{full}")));
    let asks = run(&mut editor)?;
    assert!(!says(&editor, stopped) && says(&editor, full));
    answered(&mut editor, &mut worker, asks);
    assert!(says(
        &editor,
        "the disk is full\nThe Run did not finish: the file is not saved yet, so there is no \
         directory to write into"
    ));

    // a step back changes the file as an edit does
    let (mut editor, mut worker) = opened(file())?;
    let check = take(&mut editor, 1);
    answered(&mut editor, &mut worker, check);
    run(&mut editor)?;
    click(&mut editor, "Stop")?;
    editor.update(Message::Command(Command::Undo));
    assert!(!says(&editor, stopped));
    Ok(())
}
