//! The program around the editor: its window, its dialogs, and its workers in child processes.

mod listen;
mod workers;

use std::env;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use iced::advanced::widget::operate;
use iced::{Element, Task, Widget};
use jiff::Zoned;
use polaroid_core::Document;
use polaroid_iced::board::fit;
use polaroid_iced::theme;
use polaroid_trust::User;
use polaroid_work::{Answer, Ask, Child};

use crate::canvas::BOARD;
use crate::file::asked;
use crate::log::{self, told};
use crate::{Command, Editor, Log, Message, sidebar};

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
    /// The person's directory, where a word on a plugin is written, or why there is none.
    user: Result<User, String>,
    workers: Vec<(u64, Child)>,
    /// How many workers were started, which numbers the next.
    started: u64,
    log: Log,
}

/// Runs the window on `document`, the pipeline file at `path`, with the plugins `allow` allowed
/// and the directory of `user` to write a word on a plugin into.
pub fn run(
    document: Document,
    path: PathBuf,
    allow: Vec<String>,
    user: Result<User, String>,
) -> Result<(), String> {
    let program = env::current_exe()
        .map_err(|e| format!("the program cannot find itself to start its worker: {e}"))?;
    let document = Arc::new(document);
    let boot = move || {
        let (editor, asks) = Editor::open(Arc::clone(&document), Some(path.clone()), allow.clone());
        let mut window = Window {
            editor,
            program: program.clone(),
            user: user.clone(),
            workers: Vec::new(),
            started: 0,
            log: begun(),
        };
        // the cards of a file lie anywhere, so it is opened with all of them in view
        window.note(Vec::new(), &asks);
        let begun = window.hand(asks);
        (window, begun.chain(operate(fit(BOARD))))
    };
    iced::application(boot, update, view)
        .subscription(listen::waiting)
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
        // a person's word on a plugin is written here, and the editor is told how that went
        Event::Editor(Message::Sidebar(sidebar::Message::Trust(plugin, library, is_allowed))) => {
            let user = window
                .user
                .as_ref()
                .map_err(String::clone);
            let done = user.and_then(|user| match is_allowed {
                true => user
                    .allow(&library)
                    .map(drop),
                false => user
                    .forget(&library)
                    .map(drop),
            });
            Message::Trusted(plugin, is_allowed, done)
        }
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
    let said = told(&message);
    let is_fit = message == Message::Command(Command::Fit);
    let is_other = matches!(message, Message::Command(Command::New) | Message::Loaded(_));
    let asks = window
        .editor
        .update(message);
    // another file is another session with a log of its own, and is shown with all its cards
    let is_other = is_other && !asks.is_empty();
    if is_other {
        window.log = begun();
    }
    let shown = match is_other || is_fit {
        true => operate(fit(BOARD)),
        false => Task::none(),
    };
    window.note(said, &asks);
    Task::batch([
        window
            .hand(asks)
            .chain(shown),
        asked.map(Event::Editor),
    ])
}

/// Returns the log of a session that begins now, named after the time the system's clock reads.
#[expect(
    clippy::disallowed_methods,
    reason = "the program reads the clock: a log is named after when its session began"
)]
fn begun() -> Log {
    let (stamp, start) = (Zoned::now().strftime("%Y-%m-%d_%H-%M-%S"), Instant::now());
    let mut log = Log::new(stamp.to_string(), start);
    let first = format!("the editor of polaroid for Polars {}", polars::VERSION);
    log.write(start, [first], None);
    log
}

impl Window {
    /// Writes into the log what was `said` of a message, and each question it led to.
    #[expect(
        clippy::disallowed_methods,
        reason = "the program reads the clock: a line of the log says when it was written"
    )]
    fn note(
        &mut self,
        said: Vec<String>,
        asks: &[Ask],
    ) {
        let lines = said
            .into_iter()
            .chain(
                asks.iter()
                    .map(log::asked),
            );
        let output = self.editor.output();
        self.log
            .write(Instant::now(), lines, output.as_deref());
    }
}

/// Returns the window as the editor draws it.
fn view(window: &Window) -> Element<'_, Event> {
    window
        .editor
        .view()
        .map(Event::Editor)
        .boxed()
}
