//! The program around the editor: its window, its dialogs, and its workers in child processes.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use std::{env, thread};

use iced::advanced::widget::operate;
use iced::futures::channel::mpsc::{self, UnboundedReceiver};
use iced::{Element, Subscription, Task, Widget};
use polaroid_core::Document;
use polaroid_iced::board::fit;
use polaroid_iced::theme;
use polaroid_work::{Answer, Answers, Ask, Child};

use crate::canvas::BOARD;
use crate::file::asked;
use crate::{Editor, Message};

/// What happens to the window: something of the editor's, or what the worker of a number told.
#[derive(Clone, Debug)]
enum Event {
    Editor(Message),
    Told(u64, Result<Answer, String>),
}

/// The editor and its workers, each with its number: the one that checks, then the one that runs.
struct Window {
    editor: Editor,
    program: PathBuf,
    workers: Vec<(u64, Child)>,
    /// How many workers were started, which numbers the next.
    started: u64,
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
    let boot = move || {
        let (editor, asks) = Editor::open(Arc::clone(&document), Some(path.clone()), allow.clone());
        let mut window = Window {
            editor,
            program: program.clone(),
            workers: Vec::new(),
            started: 0,
        };
        // the cards of a file lie anywhere, so it is opened with all of them in view
        let begun = window.hand(asks);
        (window, begun.chain(operate(fit(BOARD))))
    };
    iced::application(boot, update, view)
        .subscription(waiting)
        .settings(theme::settings())
        .title(|window: &Window| {
            window
                .editor
                .title()
        })
        .theme(|window: &Window| {
            window
                .editor
                .theme()
        })
        .run()
        .map_err(|e| format!("the window could not be opened: {e}"))
}

impl Window {
    /// Checks whether the worker of this `number` is one of those kept.
    fn keeps(
        &self,
        number: u64,
    ) -> bool {
        self.workers
            .iter()
            .any(|(kept, _)| *kept == number)
    }

    /// Starts one more worker with the file open in it, and returns its answers.
    fn start(&mut self) -> Task<Event> {
        self.started += 1;
        match Child::start(&self.program) {
            Ok((worker, answers)) => {
                worker.ask(self.editor.opens());
                self.workers
                    .push((self.started, worker));
                Task::stream(told(self.started, answers))
            }
            // one that cannot be started is lost
            Err(why) => {
                self.editor
                    .update(Message::Told(Err(why)));
                Task::none()
            }
        }
    }

    /// Starts a worker in place of each that is missing, and hands each of `asks` to its worker.
    fn hand(
        &mut self,
        asks: Vec<Ask>,
    ) -> Task<Event> {
        let (opened, asks): (Vec<Ask>, Vec<Ask>) = asks
            .into_iter()
            .partition(|ask| matches!(ask, Ask::Open { .. }));
        // a file that is opened is opened by new workers, as each is started
        if !opened.is_empty() {
            self.workers.clear();
        }
        let begun: Vec<_> = (self.workers.len()..2)
            .map(|_| self.start())
            .collect();
        for ask in asks {
            // a check never waits for a Run: all that is of a collect is the second worker's
            let to = match ask {
                Ask::Check { .. } | Ask::Try { .. } => 0,
                _ => 1,
            };
            if let Some((_, worker)) = self.workers.get(to) {
                worker.ask(ask);
            }
        }
        Task::batch(begun)
    }
}

/// Asks the system for a file where one is needed, tells the editor, and hands on what it asks.
fn update(
    window: &mut Window,
    event: Event,
) -> Task<Event> {
    let message = match event {
        Event::Editor(message) => message,
        Event::Told(worker, told) if window.keeps(worker) => Message::Told(told),
        // a worker that was ended tells no more, whatever was on its way
        Event::Told(..) => return Task::none(),
    };
    let asked = match message {
        Message::Load => Task::perform(asked(false), Message::Loaded),
        Message::Save
            if !window
                .editor
                .is_named() =>
        {
            Task::perform(asked(true), Message::Named)
        }
        _ => Task::none(),
    };
    // Stop, Clear and Reload end the runner's process, the one way to stop Polars and to have
    // back all that it holds; the next one is started at once
    if matches!(message, Message::Stop | Message::Clear | Message::Reload) {
        window
            .workers
            .truncate(1);
    }
    // another file is opened with all its cards in view
    let shown = match message {
        Message::New | Message::Loaded(Some(_)) => operate(fit(BOARD)),
        _ => Task::none(),
    };
    let asks = window
        .editor
        .update(message);
    Task::batch([
        window
            .hand(asks)
            .chain(shown),
        asked.map(Event::Editor),
    ])
}

/// Returns the wait of Delay as a subscription: it is begun again for each file waited for.
fn waiting(window: &Window) -> Subscription<Event> {
    match window
        .editor
        .waits()
    {
        Some(wait) => Subscription::run_with(wait, waited).map(Event::Editor),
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
fn view(window: &Window) -> Element<'_, Event> {
    window
        .editor
        .view()
        .map(Event::Editor)
        .boxed()
}

/// Returns the answers of the worker of this `number` as events, read on a thread until they end.
fn told(
    number: u64,
    answers: Answers,
) -> UnboundedReceiver<Event> {
    let (send, told) = mpsc::unbounded();
    thread::spawn(move || {
        let ended = Err("the worker has ended".to_owned());
        // a window that is closed takes no more of them, and the first refused is the last sent
        answers
            .chain([ended])
            .map(|told| Event::Told(number, told))
            .all(|event| {
                send.unbounded_send(event)
                    .is_ok()
            });
    });
    told
}
