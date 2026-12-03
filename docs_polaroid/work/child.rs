//! A worker in a child process, and one served over a pipe: the same answers, and how each ends.

use std::env::consts::EXE_SUFFIX;
use std::io::{self, Write};
use std::path::PathBuf;
use std::thread;
use std::time::Instant;

use polaroid_work::{Answer, Answers, Ask, Child, Want, Worker, serve};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::blocks::blocks;
use crate::{Result, Scratch, answer, document, file, frame, rows};

/// Starts the example program `worker`, which cargo built beside this test, as a child.
fn started() -> Result<(Child, Answers)> {
    let test = std::env::current_exe()?;
    let program = test
        .parent()
        .and_then(|deps| deps.parent())
        .ok_or("the test runs in cargo's target directory")?
        .join(format!("examples/worker{EXE_SUFFIX}"));
    match program.is_file() {
        true => Ok(Child::start(&program)?),
        false => Err(format!(
            "{} is not built: run cargo test --workspace",
            program.display()
        )
        .into()),
    }
}

/// Returns the next answer of a child that has not ended.
fn next(answers: &mut Answers) -> Result<Answer> {
    Ok(answers
        .next()
        .ok_or("the child ended")??)
}

/// Returns a check of the file `fields` at revision 4.
fn check(fields: Value) -> Result<Ask> {
    Ok(Ask::Check {
        revision: 4,
        document: document(fields)?,
        shown: vec!["top".into()],
    })
}

/// Returns a check that is out until the file `until` is there.
fn waiting(until: PathBuf) -> Result<Ask> {
    check(json!({ "nodes": [{ "id": "slow", "block": "waits", "args": { "until": until } }] }))
}

/// Returns a collect of the table `rows` at revision 7.
fn collect() -> Result<Ask> {
    Ok(Ask::Collect {
        revision: 7,
        document: document(json!({ "nodes": [rows()] }))?,
        frames: vec![Want {
            frame: frame("rows/frame")?,
            without: Vec::new(),
        }],
        facts: Vec::new(),
        writers: Vec::new(),
        is_handed_over: false,
    })
}

/// Returns a question for the first fifty rows of the table `rows`.
fn page() -> Result<Ask> {
    Ok(Ask::Rows {
        frame: frame("rows/frame")?,
        from: 0,
        len: 50,
    })
}

#[test]
fn a_child_answers_what_a_worker_on_a_thread_answers_and_rows_cross_its_pipe() -> Result {
    let (child, mut answers) = started()?;
    let mut here = Worker::new(blocks(), Err("the tests have no user".to_owned()));
    let open = || Ask::Open {
        file: None,
        allow: Vec::new(),
    };
    for ask in [
        open(),
        check(file())?,
        collect()?,
    ] {
        child.ask(ask.clone());
        assert_eq!(next(&mut answers)?, answer(&mut here, ask)?);
    }
    child.ask(page()?);
    let Answer::Rows(page) = next(&mut answers)? else {
        return Err("a page of rows is answered".into());
    };
    assert_eq!((page.revision, page.from), (7, 0));
    assert!(
        page.rows
            .equals(&df!("n" => [3i64, 1, 2], "s" => ["a", "b", "c"])?)
    );
    Ok(())
}

#[test]
fn a_page_of_rows_is_answered_while_another_question_is_out() -> Result {
    let scratch = Scratch::new()?;
    let (child, mut answers) = started()?;
    child.ask(collect()?);
    assert!(matches!(next(&mut answers)?, Answer::Collected { .. }));
    child.ask(waiting(scratch.path("go"))?);
    child.ask(page()?);
    assert!(matches!(next(&mut answers)?, Answer::Rows(_)));
    scratch.write("go", "")?;
    assert!(matches!(next(&mut answers)?, Answer::Checked(_)));
    Ok(())
}

#[test]
fn dropping_a_child_ends_its_process_whatever_it_is_doing_and_its_answers_end() -> Result {
    let scratch = Scratch::new()?;
    let (child, mut answers) = started()?;
    child.ask(waiting(scratch.path("never"))?);
    drop(child);
    assert!(
        answers
            .next()
            .is_none()
    );
    Ok(())
}

#[test]
fn a_child_that_dies_ends_its_answers_and_another_is_started_in_its_place() -> Result {
    let (child, mut answers) = started()?;
    child.ask(check(
        json!({ "nodes": [{ "id": "end", "block": "dies" }] }),
    )?);
    assert!(
        answers
            .next()
            .is_none()
    );
    // a question to a child that has ended is not asked, and nothing comes of it
    child.ask(page()?);
    assert!(
        answers
            .next()
            .is_none()
    );
    let (another, mut answers) = started()?;
    another.ask(check(file())?);
    assert!(matches!(next(&mut answers)?, Answer::Checked(_)));
    Ok(())
}

#[test]
fn serving_ends_when_the_questions_end_and_with_what_is_wrong_of_one_that_is_not_read() -> Result {
    let served = |bytes: &'static [u8]| -> Result<std::result::Result<(), String>> {
        let (asks, mut down) = io::pipe()?;
        let (_up, answers) = io::pipe()?;
        let worker = Worker::new(blocks(), Err("the tests have no user".to_owned()));
        let serving = thread::spawn(move || serve(worker, asks, answers));
        down.write_all(bytes)?;
        drop(down);
        serving
            .join()
            .map_err(|_| "serving panicked".into())
    };
    assert_eq!(served(b"")?, Ok(()));
    let cut = Err("a message of 9 bytes ended after 3 bytes".to_owned());
    assert_eq!(served(b"\x09\0\0\0\0\0\0\0abc")?, cut);
    Ok(())
}

#[test]
#[ignore = "a measurement, run by hand: it prints what a check costs through a child"]
#[expect(clippy::disallowed_methods, reason = "a measurement reads the clock")]
fn a_check_through_a_child_is_measured() -> Result {
    let nodes: Vec<Value> = (0..300)
        .map(|n| match n {
            0 => rows(),
            1 => json!({ "id": "n1", "block": "limit", "inputs": ["rows/frame"] }),
            n => json!({ "id": format!("n{n}"), "block": "limit",
                         "inputs": [format!("n{}/frame", n - 1)] }),
        })
        .collect();
    let ask = Ask::Check {
        revision: 1,
        document: document(json!({ "nodes": nodes }))?,
        shown: Vec::new(),
    };
    let began = Instant::now();
    let (child, mut answers) = started()?;
    child.ask(ask.clone());
    next(&mut answers)?;
    println!(
        "a child started and answered its first check in {:?}",
        began.elapsed()
    );
    let mut here = Worker::new(blocks(), Err("the tests have no user".to_owned()));
    let (mut through, mut alone) = (Vec::new(), Vec::new());
    for _ in 0..50 {
        let began = Instant::now();
        child.ask(ask.clone());
        next(&mut answers)?;
        through.push(began.elapsed());
        let began = Instant::now();
        answer(&mut here, ask.clone())?;
        alone.push(began.elapsed());
    }
    through.sort();
    alone.sort();
    println!(
        "a check of 300 nodes: {:?} on a thread, {:?} through a child",
        alone[25], through[25]
    );
    Ok(())
}
