//! The program around the editor: its window, and the two workers it keeps in child processes.

use std::path::PathBuf;
use std::sync::Arc;
use std::{env, thread};

use iced::advanced::widget::operate;
use iced::futures::channel::mpsc::{self, UnboundedReceiver};
use iced::{Element, Task};
use polaroid_core::Document;
use polaroid_iced::board::fit;
use polaroid_iced::theme;
use polaroid_work::{Answers, Ask, Child};

use crate::canvas::BOARD;
use crate::{Editor, Message};

/// The editor and its two workers, the one that checks before the one that runs, kept so that
/// they end with the window; none where they could not be started.
type Window = (Editor, Vec<Child>);

/// Runs the window on `document`, the pipeline file at `path`, with the plugins `allow` allowed.
pub fn run(
    document: Document,
    path: PathBuf,
    allow: Vec<String>,
) -> Result<(), String> {
    let program = env::current_exe()
        .map_err(|e| format!("the program cannot find itself to start its worker: {e}"))?;
    let document = Arc::new(document);
    // the title is the name of the file, and nothing of the program
    let title = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let boot = move || {
        let (mut editor, asks) =
            Editor::open(Arc::clone(&document), Some(path.clone()), allow.clone());
        let started: Result<Vec<_>, _> = [(); 2]
            .iter()
            .map(|()| Child::start(&program))
            .collect();
        let (workers, told) = match started {
            Ok(started) => {
                let (workers, answers): (Vec<_>, Vec<_>) = started
                    .into_iter()
                    .unzip();
                hand(&workers, asks);
                let told = answers
                    .into_iter()
                    .map(|answers| Task::stream(told(answers)));
                (workers, Task::batch(told))
            }
            Err(why) => {
                editor.update(Message::Told(Err(why)));
                (Vec::new(), Task::none())
            }
        };
        // the cards of a file lie anywhere, so the window opens with all of them in view
        ((editor, workers), Task::batch([told, operate(fit(BOARD))]))
    };
    iced::application(boot, update, view)
        .settings(theme::settings())
        .title(move |_: &Window| title.clone())
        .theme(|_: &Window| theme::light())
        .run()
        .map_err(|e| format!("the window could not be opened: {e}"))
}

/// Takes in what happened to the editor, and hands its workers what it asks then.
fn update(
    (editor, workers): &mut Window,
    message: Message,
) {
    hand(workers, editor.update(message));
}

/// Hands each of `asks` to the worker it is for: the file is opened in both, a check and a try
/// are the first one's, and all that is of a collect the second one's, so a check never waits.
fn hand(
    workers: &[Child],
    asks: Vec<Ask>,
) {
    // what is asked of workers that could not be started is asked of no one
    let [checker, runner] = workers else {
        return;
    };
    for ask in asks {
        match ask {
            Ask::Open { .. } => {
                checker.ask(ask.clone());
                runner.ask(ask);
            }
            Ask::Check { .. } | Ask::Try { .. } => checker.ask(ask),
            _ => runner.ask(ask),
        }
    }
}

/// Returns the window as the editor draws it.
fn view((editor, _): &Window) -> Element<'_, Message> {
    editor.view()
}

/// Returns the answers of a worker as messages, read on a thread of their own until they end.
fn told(answers: Answers) -> UnboundedReceiver<Message> {
    let (send, told) = mpsc::unbounded();
    thread::spawn(move || {
        let ended = Err("the worker has ended".to_owned());
        // a window that is closed takes no more of them, and the first refused is the last sent
        answers
            .chain([ended])
            .map(Message::Told)
            .all(|message| {
                send.unbounded_send(message)
                    .is_ok()
            });
    });
    told
}
