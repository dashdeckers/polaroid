//! The program around the editor: its window, its dialogs, and its workers in child processes.

mod clip;
mod deed;
mod figure;
mod listen;
mod note;
mod sheet;
mod workers;

use std::env;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use iced::backend::Api;
use iced::futures::executor::block_on;
use iced::wgpu::{Adapter, Backends, DeviceType, Instance, InstanceDescriptor};
use iced::{Backend, Element, Settings, Task, Widget};
use polaroid_core::Document;
use polaroid_iced::theme;
use polaroid_trust::User;
use polaroid_work::{Answer, Child};

use self::figure::loading;
use self::note::{begun, now};
use crate::log::told;
use crate::{Editor, Log, Message};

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
        let (editor, deeds) = Editor::open(Arc::clone(&document), path.clone(), allow.clone());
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
        let begun = window.does(Vec::new(), deeds);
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

/// Tells the editor what happened, and does what it returns.
fn update(
    window: &mut Window,
    event: Event,
) -> Task<Event> {
    let message = match event {
        Event::Editor(message) => message,
        // a worker that was ended tells no more, whatever was on its way
        Event::Told(worker, _) if !window.keeps(worker) => return Task::none(),
        Event::Told(_, Ok(Answer::Picture(drew))) => match loading(&drew) {
            Some(loading) => return loading.map(Event::Editor),
            None => Message::Told(Ok(Answer::Picture(drew))),
        },
        Event::Told(_, told) => {
            window.is_checking &= !matches!(told, Ok(Answer::Checked(_)));
            Message::Told(told)
        }
    };
    // none is kept past one that is lost, and the next question starts both anew
    if let Message::Told(Err(_)) = message {
        window
            .workers
            .clear();
        window.is_checking = false;
    }
    let said = told(&message);
    let deeds = window
        .editor
        .update(message);
    window.does(said, deeds)
}

/// Returns the window as the editor draws it.
fn view(window: &Window) -> Element<'_, Event> {
    window
        .editor
        .view()
        .map(Event::Editor)
        .boxed()
}
