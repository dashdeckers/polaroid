//! The log of a session: where it is written, and what a line of it says.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use polaroid_gui::log::{asked, told};
use polaroid_gui::{Command, Editor, Log, Message, Mode, history};
use polaroid_work::Ask;

use crate::iced_tests::kit::now;
use crate::run::file;
use crate::{Result, opened};

/// Returns an output directory for the test `name`, empty, and not made yet.
fn output(name: &str) -> PathBuf {
    let output = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("gui-log-{name}"));
    let _ = fs::remove_dir_all(&output);
    output
}

/// Writes `line` into `log` this many milliseconds after `start`, for the file of `output`.
fn write(
    log: &mut Log,
    start: Instant,
    after: u64,
    line: &str,
    output: Option<&Path>,
) {
    let now = start + Duration::from_millis(after);
    log.write(now, [line.to_owned()], output);
}

/// Returns the names of the logs in `output`, in their order.
fn logs(output: &Path) -> Result<Vec<String>> {
    let mut logs = Vec::new();
    for log in fs::read_dir(output.join(".polaroid_run/logs"))? {
        logs.push(
            log?.file_name()
                .to_string_lossy()
                .into_owned(),
        );
    }
    logs.sort();
    Ok(logs)
}

#[test]
fn a_log_waits_until_a_run_has_made_the_output_directory_and_is_written_whole_then() -> Result {
    let output = output("waits");
    let start = now();
    let mut log = Log::new("2026-12-09_10-00-00".to_owned(), start);
    // a file with no place has no output directory, and one that was never run has none yet
    write(&mut log, start, 0, "first", None);
    write(&mut log, start, 1500, "second", Some(&output));
    assert!(!output.exists());

    fs::create_dir_all(output.join(".polaroid_run"))?;
    write(&mut log, start, 62_250, "third", Some(&output));
    let file = output.join(".polaroid_run/logs/2026-12-09_10-00-00.log");
    let whole = "    0.000 first\n    1.500 second\n   62.250 third\n";
    assert_eq!(fs::read_to_string(&file)?, whole);
    write(&mut log, start, 62_500, "fourth", Some(&output));
    assert_eq!(
        fs::read_to_string(&file)?,
        format!("{whole}   62.500 fourth\n")
    );
    Ok(())
}

#[test]
fn the_newest_ten_logs_of_an_output_directory_are_kept() -> Result {
    let output = output("kept");
    fs::create_dir_all(output.join(".polaroid_run"))?;
    for minute in 10..22 {
        let start = now();
        let mut log = Log::new(format!("2026-12-09_10-{minute}-00"), start);
        write(&mut log, start, 0, "begun", Some(&output));
    }
    let kept: Vec<_> = (12..22)
        .map(|minute| format!("2026-12-09_10-{minute}-00.log"))
        .collect();
    assert_eq!(Log::KEPT, 10);
    assert_eq!(logs(&output)?, kept);
    Ok(())
}

#[test]
fn lines_that_find_no_place_are_let_go_of_but_the_newest_thousand() -> Result {
    let output = output("most");
    let start = now();
    let mut log = Log::new("2026-12-09_10-00-00".to_owned(), start);
    for line in 0..Log::WAITING + 5 {
        write(&mut log, start, 0, &line.to_string(), None);
    }
    fs::create_dir_all(output.join(".polaroid_run"))?;
    write(&mut log, start, 0, "last", Some(&output));
    let whole = fs::read_to_string(output.join(".polaroid_run/logs/2026-12-09_10-00-00.log"))?;
    assert_eq!(Log::WAITING, 1000);
    assert_eq!(
        whole
            .lines()
            .count(),
        1000
    );
    assert_eq!(whole.lines().next(), Some("    0.000 6"));
    Ok(())
}

#[test]
fn the_output_directory_is_the_one_the_file_names_beside_itself() -> Result {
    let (editor, path) = crate::file::at("output")?;
    let beside = path
        .parent()
        .ok_or("the file is in a folder")?;
    assert_eq!(editor.output(), Some(beside.join("out")));
    let (editor, _) = opened(file())?;
    assert_eq!(editor.output(), None);
    Ok(())
}

#[test]
fn a_command_a_mode_a_file_and_a_checkpoint_are_each_a_line_and_what_else_a_person_does_is_none() {
    let path = PathBuf::from("some/pipeline.json");
    let lines = [
        (Message::Command(Command::Save), "command Save"),
        (Message::Mode(Mode::Live), "mode Live"),
        (
            Message::Loaded(Some(path.clone())),
            "load `some/pipeline.json`",
        ),
        (Message::Named(Some(path)), "save as `some/pipeline.json`"),
        (Message::History(history::Message::Set), "set a checkpoint"),
        (
            Message::Told(Err("the worker has ended".to_owned())),
            "a worker is lost: the worker has ended",
        ),
    ];
    for (message, line) in lines {
        assert_eq!(told(&message), [line]);
    }
    assert_eq!(told(&Message::Wait(3)), [""; 0]);
    assert_eq!(told(&Message::Loaded(None)), [""; 0]);
    let typed = history::Message::Typed("less wobble".to_owned());
    assert_eq!(told(&Message::History(typed)), [""; 0]);
}

#[test]
fn a_run_is_logged_from_its_question_to_each_frame_it_gave_and_no_row_of_it() -> Result {
    let (mut editor, mut worker) = opened(file())?;
    let asks = editor.update(Message::Command(Command::Run));
    let questions: Vec<_> = asks
        .iter()
        .map(asked)
        .collect();
    assert_eq!(
        questions,
        ["ask collect 0: frames [sound/frame, few/frame], writers []"]
    );

    let mut answers = Vec::new();
    for ask in asks {
        worker.answer(ask, &mut |answer| answers.push(Message::Told(Ok(answer))));
    }
    let lines: Vec<_> = answers
        .iter()
        .flat_map(told)
        .collect();
    assert_eq!(
        lines,
        [
            "collected 0: 40 B held",
            "  sound/frame: 3 rows",
            "  few/frame: 2 rows",
        ]
    );
    Ok(())
}

#[test]
fn a_question_is_a_line_that_names_what_is_asked_and_holds_none_of_the_file() -> Result {
    let (editor, asks) = Editor::open(crate::document(file())?, None, Vec::new());
    let lines: Vec<_> = asks
        .iter()
        .map(asked)
        .collect();
    assert_eq!(
        lines,
        [
            "ask to open a file with no place",
            "ask check 0"
        ]
    );
    let rows = Ask::Rows {
        frame: "few/frame"
            .to_owned()
            .try_into()?,
        from: 200,
        len: 200,
    };
    assert_eq!(asked(&rows), "ask rows of few/frame from 200");
    assert_eq!(asked(&editor.opens()), "ask to open a file with no place");
    Ok(())
}

#[test]
fn a_check_is_logged_with_its_count_of_nodes() -> Result {
    let (mut editor, asks) = Editor::open(crate::document(file())?, None, Vec::new());
    let mut worker = polaroid_work::Worker::new(polaroid_builtins::blocks(), Err("no".to_owned()));
    let mut lines = Vec::new();
    for ask in asks {
        worker.answer(ask, &mut |answer| {
            let message = Message::Told(Ok(answer));
            lines.extend(told(&message));
            editor.update(message);
        });
    }
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("known: "));
    assert_eq!(lines[1], "checked 0: 2 nodes");
    Ok(())
}
