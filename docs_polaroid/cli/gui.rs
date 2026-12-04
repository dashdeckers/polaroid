//! The command `gui`, and the program as the worker of its own window.

use std::io::BufReader;
use std::process::Stdio;

use polaroid_work::{Answer, Ask, receive, send};

use crate::{Result, Scratch};

#[test]
fn gui_of_a_file_that_does_not_read_says_its_fault_and_ends_with_1_with_no_window() -> Result {
    let scratch = Scratch::new()?;
    scratch.write("torn.json", "{ \"nodes\": [")?;
    let ran = scratch.polaroid("", &["gui", "torn.json"])?;
    assert_eq!((ran.status, ran.out.as_str()), (Some(1), ""));
    assert!(
        ran.err
            .contains("torn.json")
    );
    Ok(())
}

#[test]
fn started_as_a_worker_the_program_serves_its_blocks_and_takes_no_command() -> Result {
    let scratch = Scratch::new()?;
    // the arguments are a mistake, which a worker never reads
    let mut worker = scratch
        .command("")?
        .arg("frob")
        .env("POLAROID_CHILD", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut asks = worker
        .stdin
        .take()
        .ok_or("the worker has a pipe to read")?;
    let mut open = Ask::Open {
        file: None,
        allow: Vec::new(),
    };
    send(&mut asks, &mut open)?;
    // with no more to read, the worker ends
    drop(asks);
    let answers = worker
        .stdout
        .take()
        .ok_or("the worker has a pipe to write")?;
    let Some(Answer::Known(known)) = receive(&mut BufReader::new(answers))? else {
        return Err("the worker says what it knows".into());
    };
    for block in ["limit", "plot"] {
        assert!(
            known
                .blocks
                .contains_key(block)
        );
    }
    assert_eq!(
        worker
            .wait()?
            .code(),
        Some(0)
    );
    Ok(())
}
