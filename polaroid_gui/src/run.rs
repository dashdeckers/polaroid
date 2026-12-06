//! The program around the editor: its window, its dialogs, and its workers in child processes.

mod workers;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use std::{env, thread};

use iced::advanced::widget::operate;
use iced::futures::channel::mpsc::{self, UnboundedReceiver};
use iced::{Element, Subscription, Task, Widget, event, keyboard, window};
use polaroid_core::Document;
use polaroid_iced::board::fit;
use polaroid_iced::theme;
use polaroid_work::{Answer, Child};

use crate::canvas::BOARD;
use crate::file::asked;
use crate::{Command, Editor, Message};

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
        Message::Command(Command::Load) => Task::perform(asked(false), Message::Loaded),
        Message::Command(Command::Save)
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
    if window
        .editor
        .ends(&message)
    {
        window
            .workers
            .truncate(1);
    }
    // another file is opened with all its cards in view, as Fit brings them
    let shown = match message {
        Message::Command(Command::New | Command::Fit) | Message::Loaded(Some(_)) => {
            operate(fit(BOARD))
        }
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

/// Returns the wait of Delay, begun again for each file waited for, and the keys pressed.
fn waiting(window: &Window) -> Subscription<Event> {
    let wait = match window
        .editor
        .waits()
    {
        Some(wait) => Subscription::run_with(wait, waited).map(Event::Editor),
        None => Subscription::none(),
    };
    Subscription::batch([
        wait,
        event::listen_with(pressed),
    ])
}

/// Returns the command whose shortcut was pressed, unless a widget took the key for itself.
fn pressed(
    event: iced::Event,
    status: event::Status,
    _: window::Id,
) -> Option<Event> {
    let iced::Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return None;
    };
    let command = Command::of(&key, modifiers).filter(|_| status == event::Status::Ignored)?;
    Some(Event::Editor(Message::Command(command)))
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
