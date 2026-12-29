//! The window of the editor without a screen: the editor is driven by events as a window drives
//! it, its widgets keep what they hold from one event to the next, and a worker in this process
//! answers what it asks. `glue.rs` does what the program does beside the editor, `hand.rs` what
//! a person does, and `seen.rs` lists what the window shows.

#![expect(
    clippy::disallowed_methods,
    reason = "a window is driven as a person drives the program, which reads the clock"
)]

mod glue;
mod hand;
mod seen;

use std::any::Any;
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use iced::advanced::widget::Id;
use iced::advanced::widget::operation::{Operation, Outcome, black_box};
use iced::keyboard::Modifiers;
use iced::mouse::Cursor;
use iced::{Event, Point, Rectangle, Renderer, Size, Theme, window};
use iced_test::core::renderer::{Headless, Style};
use iced_test::core::shell;
use iced_test::core::theme::Base;
use iced_test::runtime::UserInterface;
use iced_test::runtime::user_interface::Cache;
use polaroid_core::Document;
use polaroid_gui::clipboard::{self, Clipboard};
use polaroid_gui::{Editor, Message, log, sheet};
use polaroid_iced::View;
use polaroid_iced::board::fit;
use polaroid_trust::User;
use polaroid_work::{Answer, Ask, Worker};
use serde_json::Value;

pub use self::seen::Seen;

/// The size of the window as it opens.
const WINDOW: Size = Size::new(1440.0, 900.0);

/// The window of the editor without a screen: the editor, its worker, and what its widgets hold
/// between events. What a person does reaches it as events, and what the editor is told of them
/// goes through all that the program does beside the editor. One worker answers what two do in
/// the program, so a check waits for a Run.
pub struct Window {
    editor: Editor,
    worker: Worker,
    /// The person's directory, where the clipboard is kept and a word on a plugin is written.
    user: Result<User, String>,
    /// What the editor asked that the worker has not answered yet.
    asked: VecDeque<Ask>,
    /// Whether the worker answers only as `deliver` tells it, as one that is busy answers late.
    is_late: bool,
    /// When the window was opened, from which the editor is told the time.
    opened: Instant,
    size: Size,
    /// The blocks and the groups of the plugins that the worker last said it knows.
    known: (Vec<String>, Vec<String>),
    /// Where the cursor was when the menu of the canvas opened, while that is open.
    menu: Option<Point>,
    cache: Option<Cache>,
    renderer: Renderer,
    cursor: Point,
    modifiers: Modifiers,
    /// Where a figure is written that the person saves.
    folder: PathBuf,
    /// Whether the left button is held.
    is_pressed: bool,
    /// What the editor was told and asked since `told` last returned it, a line for each.
    told: Vec<String>,
}

/// The operation that finds where the board of the canvas lies in the window.
struct Where(Option<Rectangle>);

impl Operation for Where {
    fn traverse(
        &mut self,
        operate: &mut dyn FnMut(&mut dyn Operation),
    ) {
        operate(self);
    }

    fn custom(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        _state: &mut dyn Any,
    ) {
        if id == Some(&Id::new("canvas")) {
            self.0 = Some(bounds);
        }
    }
}

impl Window {
    /// Opens the pipeline file at `path` in a window, for the person whose directory `user` is.
    /// A figure that the person saves is written into `folder`.
    pub fn open(
        path: &Path,
        user: Result<User, String>,
        folder: &Path,
    ) -> Window {
        let document: Document =
            serde_json::from_slice(&fs::read(path).expect("the file is read")).expect("it reads");
        fs::create_dir_all(folder).expect("the folder is made");
        let settings = polaroid_iced::theme::settings();
        for font in settings.fonts {
            iced_test::renderer::graphics::text::font_system()
                .write()
                .expect("the fonts are free")
                .load_font(font);
        }
        let renderer = iced::futures::executor::block_on(Renderer::new(
            iced_test::core::renderer::Settings {
                font: settings.font,
                text_size: settings.text_size,
                line_height: settings.line_height,
                metrics_hinting: settings.metrics_hinting,
            },
            Some("vello_cpu"),
        ))
        .expect("a renderer without a window");
        let (editor, asks) = Editor::open(Arc::new(document), Some(path.to_path_buf()), Vec::new());
        let mut window = Window {
            editor,
            worker: worker(&user),
            user,
            asked: VecDeque::new(),
            is_late: false,
            opened: Instant::now(),
            size: WINDOW,
            known: Default::default(),
            menu: None,
            cache: Some(Cache::default()),
            renderer,
            cursor: Point::new(WINDOW.width / 2.0, WINDOW.height / 2.0),
            modifiers: Modifiers::default(),
            folder: folder.to_path_buf(),
            is_pressed: false,
            told: Vec::new(),
        };
        // the clipboard is read as the window opens
        if let Ok(user) = &window.user {
            let read = match Clipboard::read(user.directory()) {
                Ok(entries) => clipboard::Message::Read(entries),
                Err(why) => clipboard::Message::Unkept(why),
            };
            window
                .editor
                .update(Message::Clipboard(read));
        }
        window.answer(asks);
        // the window opens with all its cards in view
        window.fit();
        window.settle();
        window
    }

    /// Asks the board of the canvas for the view that shows all its cards, and tells the editor.
    fn fit(&mut self) {
        let mut fit = fit("canvas");
        self.with(|ui, renderer, _| ui.operate(renderer, &mut black_box(&mut fit)));
        if let Outcome::Some(view) = fit.finish() {
            self.tell(Message::View(view));
        }
    }

    /// Does `act` on the window as it is built now, and keeps what its widgets hold after it.
    fn with<T>(
        &mut self,
        act: impl FnOnce(&mut UserInterface<'_, Message, Theme, Renderer>, &mut Renderer, Cursor) -> T,
    ) -> T {
        let cache = self
            .cache
            .take()
            .unwrap_or_default();
        let mut ui = UserInterface::build(self.editor.view(), self.size, cache, &mut self.renderer);
        let done = act(&mut ui, &mut self.renderer, Cursor::Available(self.cursor));
        self.cache = Some(ui.into_cache());
        done
    }

    /// Hands `asks` to the worker, which answers them at once unless it is late. A check that waits
    /// goes where one of a newer file comes, as the program ends its worker then.
    fn answer(
        &mut self,
        asks: Vec<Ask>,
    ) {
        let asked = asks
            .iter()
            .map(|ask| format!("ASK {}", log::asked(ask)));
        self.told
            .extend(asked);
        if asks
            .iter()
            .any(|ask| matches!(ask, Ask::Check { .. }))
        {
            self.asked
                .retain(|ask| !matches!(ask, Ask::Check { .. }));
        }
        self.asked
            .extend(asks);
        if !self.is_late {
            self.deliver(usize::MAX);
        }
    }

    /// Has the worker answer the first `count` questions that wait, takes in what the editor
    /// asks on each answer, and sets the sheets of the notes it shows.
    pub fn deliver(
        &mut self,
        mut count: usize,
    ) {
        loop {
            while count > 0
                && let Some(ask) = self
                    .asked
                    .pop_front()
            {
                count -= 1;
                let Window {
                    editor,
                    worker,
                    asked,
                    told,
                    known,
                    ..
                } = self;
                worker.answer(ask, &mut |answer| {
                    if let Answer::Known(answer) = &answer {
                        let names = |names: Vec<&String>| {
                            names
                                .into_iter()
                                .cloned()
                                .collect()
                        };
                        *known = (
                            names(
                                answer
                                    .blocks
                                    .keys()
                                    .collect(),
                            ),
                            names(
                                answer
                                    .groups
                                    .keys()
                                    .collect(),
                            ),
                        );
                    }
                    let answer = Message::Told(Ok(answer));
                    let lines = log::told(&answer)
                        .into_iter()
                        .map(|line| format!("ANSWER {line}"));
                    told.extend(lines);
                    let asks = editor.update(answer);
                    told.extend(
                        asks.iter()
                            .map(|ask| format!("ASK {}", log::asked(ask))),
                    );
                    asked.extend(asks);
                });
            }
            let sets = self.editor.sets();
            if sets.is_empty() {
                break;
            }
            for markup in sets {
                let set = sheet::set(&markup);
                let asks = self
                    .editor
                    .update(Message::Sheet(markup, set));
                self.asked
                    .extend(asks);
            }
        }
        self.editor.clocked(
            self.opened
                .elapsed(),
        );
    }

    /// Returns how many questions wait for the worker.
    pub fn waiting(&self) -> usize {
        self.asked.len()
    }

    /// Has the worker answer late from now, only as `deliver` tells it, or at once again.
    pub fn late(
        &mut self,
        is_late: bool,
    ) {
        self.is_late = is_late;
        if !is_late {
            self.deliver(usize::MAX);
        }
    }

    /// Draws frames until the window tells nothing more.
    fn settle(&mut self) {
        for frame in 0..40 {
            let now = Instant::now() + Duration::from_millis(16 * frame);
            let redraw = Event::Window(window::Event::RedrawRequested(now));
            if !self.give(&[redraw]) && frame > 12 {
                break;
            }
        }
    }

    /// Gives one event to the window and has it settle.
    fn event(
        &mut self,
        event: Event,
    ) {
        self.give(&[event]);
        self.settle();
    }

    /// Returns where the cursor is.
    pub fn cursor(&self) -> Point {
        self.cursor
    }

    /// Returns the modifier keys that are held.
    pub fn held(&self) -> Modifiers {
        self.modifiers
    }

    /// Checks whether the left button is held.
    pub fn is_pressed(&self) -> bool {
        self.is_pressed
    }

    /// Returns how far the canvas is zoomed in.
    pub fn zoom(&self) -> f32 {
        self.editor
            .board()
            .zoom
    }

    /// Returns the blocks and the groups of the plugins that the worker knows.
    pub fn known(&self) -> &(Vec<String>, Vec<String>) {
        &self.known
    }

    /// Returns where the cursor was when the menu of the canvas opened, while that is open.
    pub fn menu(&self) -> Option<Point> {
        self.menu
    }

    /// Returns where the board of the canvas lies in the window.
    pub fn board(&mut self) -> Rectangle {
        self.with(|ui, renderer, _| {
            let mut board = Where(None);
            ui.operate(renderer, &mut board);
            board.0
        })
        .expect("the canvas is shown")
    }

    /// Returns where the part `bounds` of the canvas lies in the window.
    pub fn onto(
        &mut self,
        bounds: Rectangle,
    ) -> Rectangle {
        let corner = self
            .board()
            .position();
        let View { pan, zoom } = self.editor.board();
        Rectangle::new(
            Point::new(
                corner.x + pan.x + bounds.x * zoom,
                corner.y + pan.y + bounds.y * zoom,
            ),
            Size::new(bounds.width * zoom, bounds.height * zoom),
        )
    }

    /// Returns what the editor was told since this was last asked, and empties it.
    pub fn told(&mut self) -> Vec<String> {
        self.told
            .drain(..)
            .collect()
    }

    /// Returns the size of the window.
    pub fn size(&self) -> Size {
        self.size
    }

    /// Returns the file as it stands.
    pub fn document(&self) -> Value {
        serde_json::to_value(
            &**self
                .editor
                .document(),
        )
        .expect("a file is written")
    }

    /// Returns the editor, to read what it shows.
    pub fn editor(&self) -> &Editor {
        &self.editor
    }

    /// Returns the window as it is drawn now, `scale` pixels to a point: its pixels, and how many
    /// of them lie across and down.
    pub fn shot(
        &mut self,
        scale: f32,
    ) -> (Vec<u8>, Size<u32>) {
        let theme = self.editor.theme();
        let base = theme.base();
        let size = Size::new(
            (self.size.width * scale) as u32,
            (self.size.height * scale) as u32,
        );
        let now = Instant::now();
        let mut bus = shell::Bus::new();
        let rgba = self.with(|ui, renderer, cursor| {
            let redraw = Event::Window(window::Event::RedrawRequested(now));
            let _ = ui.update(
                &window::Headless,
                &shell::Waker::noop(),
                &[redraw],
                cursor,
                renderer,
                &mut bus,
            );
            let style = Style {
                text_color: base.text_color,
            };
            ui.draw(renderer, &theme, &style, cursor);
            renderer.screenshot(size, scale, base.background_color)
        });
        (rgba, size)
    }
}

/// Returns a worker over the built-in blocks and those of the plots, as the program starts one.
fn worker(user: &Result<User, String>) -> Worker {
    let blocks = polaroid_builtins::blocks()
        .into_iter()
        .chain(polaroid_plot::blocks());
    Worker::new(blocks.collect(), user.clone())
}
