//! The program around the editor: its window, and the worker it keeps in a child process.

use std::path::PathBuf;
use std::sync::Arc;
use std::{env, thread};

use iced::advanced::widget::operate;
use iced::futures::channel::mpsc::{self, UnboundedReceiver};
use iced::{Element, Task};
use polaroid_core::Document;
use polaroid_iced::board::fit;
use polaroid_iced::theme;
use polaroid_work::{Answers, Child};

use crate::canvas::BOARD;
use crate::{Editor, Message};

/// The editor, and the worker that checks its file, kept so that it ends with the window.
type Window = (Editor, Option<Child>);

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
        let (checker, told) = match Child::start(&program) {
            Ok((checker, answers)) => {
                asks.into_iter()
                    .for_each(|ask| checker.ask(ask));
                (Some(checker), Task::stream(told(answers)))
            }
            Err(why) => {
                editor.update(Message::Told(Err(why)));
                (None, Task::none())
            }
        };
        // the cards of a file lie anywhere, so the window opens with all of them in view
        ((editor, checker), Task::batch([told, operate(fit(BOARD))]))
    };
    iced::application(boot, update, view)
        .settings(theme::settings())
        .title(move |_: &Window| title.clone())
        .theme(|_: &Window| theme::light())
        .run()
        .map_err(|e| format!("the window could not be opened: {e}"))
}

/// Takes in what happened to the editor, and hands its worker what it asks then.
fn update(
    (editor, checker): &mut Window,
    message: Message,
) {
    let asks = editor.update(message);
    // what is asked of a worker that could not be started is asked of no one
    if let Some(checker) = checker {
        asks.into_iter()
            .for_each(|ask| checker.ask(ask));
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
