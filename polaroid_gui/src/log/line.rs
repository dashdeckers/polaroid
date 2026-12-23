//! What the log says of a message and of a question: names, counts and faults, and no data.

use polaroid_work::{Answer, Ask, Picture};

use crate::toolbar::bytes;
use crate::{Message, Mode, history};

/// Returns the lines of `message` if the log keeps it: a command, a mode, a file, an answer.
pub fn told(message: &Message) -> Vec<String> {
    let line = match message {
        Message::Command(command) => format!("command {}", command.name()),
        Message::Mode(Mode::Live) => "mode Live".to_owned(),
        Message::Mode(Mode::Delay) => "mode Delay".to_owned(),
        Message::Mode(Mode::Manual) => "mode Manual".to_owned(),
        Message::Loaded(Some(path)) => format!("load `{}`", path.display()),
        Message::Named(Some(path)) => format!("save as `{}`", path.display()),
        Message::Trusted(plugin, true, Ok(())) => format!("plugin `{plugin}` allowed"),
        Message::Trusted(plugin, false, Ok(())) => format!("plugin `{plugin}` forgotten"),
        Message::Trusted(plugin, _, Err(why)) => format!("plugin `{plugin}` stays as it is: {why}"),
        Message::History(history::Message::Set) => "set a checkpoint".to_owned(),
        Message::History(history::Message::Go(_)) => "go to a checkpoint".to_owned(),
        Message::Told(Err(why)) => format!("a worker is lost: {why}"),
        Message::Told(Ok(answer)) => return answered(answer),
        Message::Drawn(picture, _) => pictured(picture),
        _ => return Vec::new(),
    };
    vec![line]
}

/// Returns the line of a picture that a worker drew.
fn pictured(picture: &Picture) -> String {
    format!("picture of {}, row {}", picture.frame, picture.row)
}

/// Returns the line of the question `ask`, as it is handed to a worker.
pub fn asked(ask: &Ask) -> String {
    let listed = |names: Vec<String>| names.join(", ");
    match ask {
        Ask::Open { file: None, .. } => "ask to open a file with no place".to_owned(),
        Ask::Open {
            file: Some(file), ..
        } => format!("ask to open `{}`", file.display()),
        Ask::Check { revision, .. } => format!("ask check {revision}"),
        Ask::Collect {
            revision,
            frames,
            writers,
            ..
        } => {
            let frames = frames
                .iter()
                .map(|want| {
                    want.frame
                        .to_string()
                });
            let writers = writers
                .iter()
                .map(ToString::to_string);
            format!(
                "ask collect {revision}: frames [{}], writers [{}]",
                listed(frames.collect()),
                listed(writers.collect())
            )
        }
        Ask::Rows { frame, from, .. } => format!("ask rows of {frame} from {from}"),
        Ask::Copy { frame, .. } => format!("ask copy of {frame}"),
        Ask::Picture { frame, row, .. } => format!("ask picture of {frame}, row {row}"),
        Ask::Locate => "ask locate".to_owned(),
    }
}

/// Returns the lines of `answer`: a collect is said frame by frame, and no row of it.
fn answered(answer: &Answer) -> Vec<String> {
    let line = match answer {
        Answer::Known(known) => format!("known: {} blocks", known.blocks.len()),
        Answer::Checked(check) => {
            let checked = format!("checked {}: {} nodes", check.revision, check.nodes.len());
            let faults = check
                .file
                .iter()
                .map(|fault| format!("  {fault}"));
            return [checked]
                .into_iter()
                .chain(faults)
                .collect();
        }
        Answer::Collected {
            revision,
            frames,
            written,
            size,
            ..
        } => {
            let held = format!("collected {revision}: {} held", bytes(*size));
            let frames = frames
                .iter()
                .map(|(frame, gave)| match gave {
                    Ok(head) => format!("  {frame}: {} rows", head.height),
                    Err(fault) => format!("  {frame}: {fault}"),
                });
            // the question names the writers, so only that they did not write is a line
            let unwritten = written
                .as_ref()
                .err()
                .map(|fault| format!("  the writers did not write: {fault}"));
            let lines = [held]
                .into_iter()
                .chain(frames)
                .chain(unwritten);
            return lines.collect();
        }
        Answer::Rows(rows) => format!("rows of {} from {}", rows.frame, rows.from),
        Answer::Copied(text) => format!("copied {} characters", text.chars().count()),
        Answer::Picture(picture) => pictured(picture),
        Answer::Located(None) => "located nothing".to_owned(),
        Answer::Located(Some(fault)) => format!("located: {fault}"),
        Answer::Refused(why) => format!("refused: {why}"),
    };
    vec![line]
}
