//! The program around the editor: its window, and the two workers it keeps in child processes.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use std::{env, thread};

use iced::advanced::widget::operate;
use iced::futures::channel::mpsc::{self, UnboundedReceiver};
use iced::{Element, Subscription, Task};
use polaroid_core::Document;
use polaroid_iced::board::fit;
use polaroid_iced::theme;
use polaroid_work::{Answers, Ask, Child};

use crate::canvas::BOARD;
use crate::{Editor, Message};

/// The editor and what its workers are started with and asked first, and the workers: the one
/// that checks and then the one that runs, kept so that they end with the window.
struct Window {
    editor: Editor,
    program: PathBuf,
    open: Vec<Ask>,
    workers: Vec<Child>,
}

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
        let (editor, asks) = Editor::open(Arc::clone(&document), Some(path.clone()), allow.clone());
        // the file is opened in each worker as it is started, and the rest is asked then
        let (open, asks) = asks
            .into_iter()
            .partition(|ask| matches!(ask, Ask::Open { .. }));
        let mut window = Window {
            editor,
            program: program.clone(),
            open,
            workers: Vec::new(),
        };
        // the cards of a file lie anywhere, so the window opens with all of them in view
        let begun = [
            window.start(),
            window.start(),
            operate(fit(BOARD)),
        ];
        hand(&window.workers, asks);
        (window, Task::batch(begun))
    };
    iced::application(boot, update, view)
        .subscription(waiting)
        .settings(theme::settings())
        .title(move |_: &Window| title.clone())
        .theme(|window: &Window| {
            window
                .editor
                .theme()
        })
        .run()
        .map_err(|e| format!("the window could not be opened: {e}"))
}

impl Window {
    /// Starts one more worker with the file open in it, and returns its answers; one that
    /// cannot be started is told to the editor as lost.
    fn start(&mut self) -> Task<Message> {
        match Child::start(&self.program) {
            Ok((worker, answers)) => {
                for open in &self.open {
                    worker.ask(open.clone());
                }
                self.workers
                    .push(worker);
                Task::stream(told(answers))
            }
            Err(why) => {
                self.editor
                    .update(Message::Told(Err(why)));
                Task::none()
            }
        }
    }
}

/// Takes in what happened to the editor, and hands its workers what it asks then.
fn update(
    window: &mut Window,
    message: Message,
) -> Task<Message> {
    // Stop, Clear and Reload end the runner's process, the one way to stop Polars and to have
    // back all that it holds; the next one is started at once
    let told = match message {
        Message::Stop | Message::Clear | Message::Reload => {
            window
                .workers
                .truncate(1);
            window.start()
        }
        _ => Task::none(),
    };
    let asks = window
        .editor
        .update(message);
    hand(&window.workers, asks);
    told
}

/// Hands each of `asks` to the worker it is for: a check and a try are the first one's, and all
/// that is of a collect the second one's, so a check never waits for a Run.
fn hand(
    workers: &[Child],
    asks: Vec<Ask>,
) {
    for ask in asks {
        let to = match ask {
            Ask::Check { .. } | Ask::Try { .. } => 0,
            _ => 1,
        };
        // what is asked of a worker that could not be started is asked of no one
        if let Some(worker) = workers.get(to) {
            worker.ask(ask);
        }
    }
}

/// Returns the wait of Delay as a subscription: it is begun again for each file waited for.
fn waiting(window: &Window) -> Subscription<Message> {
    match window
        .editor
        .waits()
    {
        Some(wait) => Subscription::run_with(wait, waited),
        None => Subscription::none(),
    }
}

/// Returns what says, once the wait is over, which file was waited for.
fn waited(&(wait, revision): &(Duration, u64)) -> UnboundedReceiver<Message> {
    let (send, waited) = mpsc::unbounded();
    thread::spawn(move || {
        thread::sleep(wait);
        // a wait that another has replaced has no one to tell
        send.unbounded_send(Message::Waited(revision))
            .ok();
    });
    waited
}

/// Returns the window as the editor draws it.
fn view(window: &Window) -> Element<'_, Message> {
    window.editor.view()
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
