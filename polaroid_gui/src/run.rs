//! The program around the editor: its window, its dialogs, and its workers in child processes.

mod clip;
mod figure;
mod listen;
mod note;
mod sheet;
mod workers;

use std::env;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use iced::advanced::widget::operate;
use iced::backend::Api;
use iced::futures::executor::block_on;
use iced::wgpu::{Adapter, Backends, DeviceType, Instance, InstanceDescriptor};
use iced::widget::operation::focus;
use iced::widget::operation::text_input::select_all;
use iced::{Backend, Element, Settings, Task, Widget};
use polaroid_core::Document;
use polaroid_iced::board::fit;
use polaroid_iced::theme;
use polaroid_trust::User;
use polaroid_work::{Answer, Child};

use self::clip::{cells, clips, clock};
use self::figure::{loading, saved};
use self::note::{begun, now};
use crate::canvas::BOARD;
use crate::card::{self, gallery};
use crate::file::asked;
use crate::log::told;
use crate::{Command, Editor, Log, Message, clipboard, sidebar};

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
    /// Whether the worker that checks has a check to answer.
    is_checking: bool,
    /// How many workers were started, which numbers the next.
    started: u64,
    /// When the window was opened, from which the editor is told the time.
    opened: Instant,
    log: Log,
}

/// Runs the window on `document`, the pipeline file at `path` or one with no place yet, with the
/// plugins `allow` allowed and the directory of `user` to write a word on a plugin into.
pub fn run(
    document: Document,
    path: Option<PathBuf>,
    allow: Vec<String>,
    user: Result<User, String>,
) -> Result<(), String> {
    let program = env::current_exe()
        .map_err(|e| format!("the program cannot find itself to start its worker: {e}"))?;
    let document = Arc::new(document);
    let boot = move || {
        let (editor, asks) = Editor::open(Arc::clone(&document), path.clone(), allow.clone());
        let mut window = Window {
            editor,
            program: program.clone(),
            user: user.clone(),
            workers: Vec::new(),
            is_checking: false,
            started: 0,
            opened: now(),
            log: begun(),
        };
        window.read();
        window.note(Vec::new(), &asks);
        let begun = Task::batch([
            window.hand(asks),
            window.sheets(),
            // the cards of a file lie anywhere, so it is opened with all of them in view
            operate(fit(BOARD)).map(|view| Event::Editor(Message::View(view))),
        ]);
        (window, begun)
    };
    iced::application(boot, update, view)
        .subscription(listen::waiting)
        .settings(Settings {
            backend: backend(),
            ..theme::settings()
        })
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

/// Returns what the window draws with, unless `ICED_BACKEND` names another.
fn backend() -> Backend {
    match Backend::default() {
        // an old driver makes Vulkan flicker there
        Backend::Best if cfg!(windows) => Backend::Hardware(Api::DirectX12),
        Backend::Best if cfg!(target_os = "linux") && !has_gpu() => Backend::Software,
        named => named,
    }
}

/// Returns whether a graphics card has a driver for Vulkan, since that of the processor is slow.
fn has_gpu() -> bool {
    let vulkan = Instance::new(InstanceDescriptor {
        backends: Backends::VULKAN,
        ..InstanceDescriptor::new_without_display_handle()
    });
    block_on(vulkan.enumerate_adapters(Backends::VULKAN))
        .iter()
        .map(Adapter::get_info)
        .any(|gpu| gpu.device_type != DeviceType::Cpu)
}

/// Asks the system for a file where one is needed, tells the editor, and hands on what it asks.
fn update(
    window: &mut Window,
    event: Event,
) -> Task<Event> {
    let message = match event {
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
        Event::Told(worker, Ok(Answer::Picture(drew))) if window.keeps(worker) => {
            match loading(&drew) {
                Some(loading) => return loading.map(Event::Editor),
                None => Message::Told(Ok(Answer::Picture(drew))),
            }
        }
        Event::Told(worker, told) if window.keeps(worker) => {
            window.is_checking &= !matches!(told, Ok(Answer::Checked(_)));
            Message::Told(told)
        }
        // a worker that was ended tells no more, whatever was on its way
        Event::Told(..) => return Task::none(),
    };
    let asked = match message.command() {
        Some(Command::Load) => Task::perform(asked(false), Message::Loaded),
        Some(Command::Save)
            if !window
                .editor
                .is_named() =>
        {
            Task::perform(asked(true), Message::Named)
        }
        // the editor is told what the clock read with the copy it is to make
        Some(command @ (Command::Copy | Command::Cut))
            if window
                .editor
                .takes(command) =>
        {
            let copy = clipboard::Message::Copy(clock(), command == Command::Cut);
            Task::done(Message::Clipboard(copy))
        }
        _ => Task::none(),
    };
    let figure = match &message {
        Message::Card(key, card::Message::Gallery(gallery::Message::Save)) => window
            .editor
            .figure(*key),
        _ => None,
    };
    let saved = figure.map(|figure| Task::perform(saved(figure), Message::Saved));
    let clips = clips(&message);
    let (cells, focused) = (cells(&message), message.focuses());
    // Stop and Clear end the runner's process, the one way to stop Polars and free what it holds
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
        true => operate(fit(BOARD)).map(Message::View),
        false => Task::none(),
    };
    window.note(said, &asks);
    Task::batch([
        window.hand(asks),
        shown.map(Event::Editor),
        asked.map(Event::Editor),
        window.sheets(),
        saved.map_or_else(Task::none, |saved| saved.map(Event::Editor)),
        clips.map_or_else(Task::none, |is_copy| window.keep(is_copy)),
        cells,
        focused.map_or_else(Task::none, |id| focus(id).chain(select_all(id))),
    ])
}

/// Returns the window as the editor draws it.
fn view(window: &Window) -> Element<'_, Event> {
    window
        .editor
        .view()
        .map(Event::Editor)
        .boxed()
}
