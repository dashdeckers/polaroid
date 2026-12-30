//! The editor: the file, what its workers told of it, and what is shown of both.

mod ask;
mod carry;
mod clip;
mod collect;
mod command;
mod file;
mod focus;
mod gallery;
mod message;
mod open;
mod over;
mod rate;
mod said;
mod select;
mod sheet;
mod show;
mod stack;
mod view;
mod zoom;

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;
use std::time::Duration;

use iced::Point;
use polaroid_core::{Document, Name};
use polaroid_edit::List;
use polaroid_iced::theme::Scheme;
use polaroid_iced::{Help, View};
use polaroid_work::{Answer, Ask};

pub use self::collect::Mode;
pub use self::gallery::PACE;
pub use self::message::Message;
use self::message::{CHANGED, LEAST, MOST, STEP};
use self::over::Open;
use self::rate::Rate;
use self::said::Said;
use crate::canvas::menu;
use crate::card::{self, Instruction, Typing};
use crate::clipboard::Clipboard;
use crate::{Canvas, Chosen, File, Keys, Lies, PAGE, Shown, Told, Undo, glass, sidebar, tags};

/// The editor: the file, what the workers told, and what follows from both.
pub struct Editor {
    /// The file as it stands now; replaced whole by every edit.
    document: Arc<Document>,
    /// The number of the file that stands; a question carries it, and its answer brings it back.
    /// Files that differ in `ui` alone have one number, and a step back or forward brings the
    /// number with its file.
    revision: u64,
    /// The newest number given: an edit of what the core reads makes a file never seen, which
    /// takes the next.
    newest: u64,
    file: File,
    keys: Keys,
    undo: Undo,
    told: Told,
    /// The revision a check was asked of last, so that none is checked twice.
    checking: Option<u64>,
    /// Whether a collect is out at the runner.
    is_collecting: bool,
    mode: Mode,
    /// How long Delay waits after the check of the newest file.
    delay: Duration,
    rate: Rate,
    /// What follows from the file and the answers; made again when either changes.
    shown: Shown,
    /// What is typed into a field of a card and the file does not hold.
    typing: Option<Typing>,
    /// What is told once at the foot of the window, as why an edit was refused.
    said: Said,
    /// Why a worker was lost, if one was, until the file is opened anew.
    lost: Option<String>,
    scheme: &'static Scheme,
    help: Help,
    sidebar: sidebar::State,
    tags: tags::State,
    glass: glass::State,
    /// How a person chose the chains of expressions to be drawn.
    chain: card::chain::State,
    carry: crate::carry::State,
    /// The chip the cursor is on, whose users are ringed.
    peek: Option<Name>,
    /// Where the canvas shown is panned and zoomed to, and each canvas on the way out of it.
    boards: HashMap<Canvas, View>,
    /// Where in the window the newest right press was, and what lies open over the window.
    aimed: Point,
    open: Option<Open>,
    /// The cards and chips a person selected, which move as one and take a command together.
    selected: BTreeSet<Lies>,
    /// Which canvas is shown, what is ticked inside group cards and which cards are on top of
    /// their stacks: gone with the window.
    chosen: Chosen,
    /// What was copied, which the program reads from its file and writes there.
    clipboard: Clipboard,
}

impl Editor {
    /// Takes in what happened, makes what is shown follow it, and returns what to ask a worker.
    pub fn update(
        &mut self,
        message: Message,
    ) -> Vec<Ask> {
        let mut asks = Vec::new();
        // a field that loses the focus to what opens is not told of it, and is left here
        let is_left = self
            .focuses(&message)
            .is_some();
        // what a field held goes with it, and why it was refused too
        if is_left
            || matches!(
                message,
                Message::Card(_, card::Message::Left)
                    | Message::Sidebar(
                        sidebar::Message::Left | sidebar::Message::Form(_, card::Message::Left),
                    )
            )
        {
            self.said.refused = None;
        }
        if is_left {
            self.give();
            self.typing = None;
            self.sidebar
                .forget();
        }
        let is_ended = self.ends(&message);
        // what the hand does on the canvas is a step of its own, and so is a command
        if matches!(message, Message::Edit(_) | Message::Command(_)) {
            self.undo.end();
        }
        match message {
            // a worker started beside others tells what they told
            Message::Told(Ok(Answer::Known(known)))
                if self
                    .told
                    .knows(&known) => {}
            Message::Told(Ok(answer)) => {
                if is_ended {
                    self.said.run = Some(CHANGED);
                    self.end();
                }
                // forms are made by the blocks and kernels known, so none is kept past them
                if let Answer::Known(known) = &answer {
                    self.shown = Shown::default();
                    for (name, group) in &known.groups {
                        let list = List::Library(name.as_str().into());
                        self.keys
                            .know(&list, group.nodes.len());
                    }
                }
                if let Answer::Collected { frames, .. } = &answer {
                    self.is_collecting = false;
                    // each page is asked from where the one held begins, as its table stays there
                    let gave = frames
                        .iter()
                        .filter(|(_, gave)| gave.is_ok());
                    asks.extend(gave.map(|(frame, _)| {
                        Ask::Rows {
                            frame: frame.clone(),
                            from: self
                                .told
                                .rows
                                .get(frame)
                                .map_or(0, |held| held.from),
                            len: PAGE,
                        }
                    }));
                }
                self.told
                    .take(answer);
            }
            Message::Told(Err(why)) => self.lost = Some(why),
            Message::Drawn(drew, loaded) => self
                .told
                .draw(*drew, Some(loaded)),
            Message::Edit(edit) => self.edit(&edit),
            Message::Command(command) => asks = self.command(command),
            Message::Pressed => self.undo.end(),
            Message::Back => {
                self.open = None;
                self.carried(crate::carry::Message::Back);
            }
            Message::Loaded(Some(path)) => asks = self.load(path),
            Message::Named(Some(path)) => asks = self.save(path),
            // the program writes a word on a plugin, and tells that it is
            Message::Loaded(None) | Message::Named(None) | Message::Trust(..) => {}
            Message::Trusted(_, _, Err(why)) => self.said.failed = Some(why),
            Message::Trusted(plugin, is_allowed, Ok(())) => {
                asks = self.reopen((!is_allowed).then_some(&plugin));
            }
            Message::Look => asks = self.reopen(None),
            Message::Clipboard(message) => self.clip(message),
            Message::Mode(mode) => self.mode = mode,
            Message::Glass(glass::Message::Open) => self.open = Some(Open::Glass),
            Message::Glass(message) => self
                .glass
                .update(message),
            Message::Card(key, card::Message::Fold(of, turn, is_on)) => {
                self.chosen
                    .folds
                    .insert((key, of, turn), is_on);
            }
            Message::Card(_, card::Message::Chain(message))
            | Message::Sidebar(sidebar::Message::Form(_, card::Message::Chain(message))) => self
                .chain
                .update(message),
            Message::Card(key, card::Message::Laid(call, told)) => {
                self.chain
                    .update(card::chain::Message::Lay(call, true));
                return self.update(Message::Card(key, *told));
            }
            Message::Sidebar(sidebar::Message::Form(name, card::Message::Laid(call, told))) => {
                self.chain
                    .update(card::chain::Message::Lay(call, true));
                return self.update(Message::Sidebar(sidebar::Message::Form(name, *told)));
            }
            Message::Card(_, card::Message::Open(name))
            | Message::Sidebar(sidebar::Message::Form(_, card::Message::Open(name))) => {
                let known = self
                    .told
                    .known
                    .as_ref();
                if let Some(edit) = self
                    .sidebar
                    .open(&name, &self.document, known)
                {
                    self.edit(&edit);
                }
            }
            // a right press closes what lies open, and what it is on may open its own
            Message::Aimed(at) => {
                (self.aimed, self.open) = (at, None);
                self.tags
                    .typed
                    .clear();
            }
            Message::Tags(tags::Message::Pick(name)) => self.open = Some(Open::Entry(name)),
            Message::Card(key, card::Message::Tag) => self.open = Some(Open::Card(key)),
            Message::Tags(message) => {
                let carrier = self.carrier();
                let edit =
                    self.tags
                        .update(message, &self.document, carrier.as_ref(), &mut self.glass);
                if let Some(edit) = edit {
                    self.edit(&edit);
                }
            }
            Message::Carry(message)
            | Message::Card(_, card::Message::Carry(message))
            | Message::Sidebar(sidebar::Message::Form(_, card::Message::Carry(message))) => {
                match self.carried(message) {
                    Some(edit) => self.edit(&edit),
                    None => return asks,
                }
            }
            Message::View(view) => {
                self.boards.insert(
                    self.canvas()
                        .clone(),
                    view,
                );
                return asks;
            }
            Message::Peek(name) => {
                self.peek = name;
                return asks;
            }
            Message::Menu(menu::Message::Pick(pick)) => asks = self.pick(&pick),
            Message::Menu(menu::Message::At(at)) => self.open = Some(Open::Menu(at)),
            Message::Selected(lies) => {
                self.selected = BTreeSet::from_iter(lies);
                return asks;
            }
            Message::Show(canvas) => {
                (self.chosen.canvas, self.open) = (canvas, None);
            }
            Message::Sidebar(message) => {
                let around = self.told.around();
                let edit = self
                    .sidebar
                    .update(message, &self.document, &around, &self.clipboard);
                if let Some(edit) = edit {
                    self.edit(&edit);
                }
            }
            Message::Wait(steps) => self.wait(steps),
            // a wait counts only for the file that stands, in the mode it was begun in
            Message::Waited(revision) => {
                let is_awaited = self
                    .waits()
                    .is_some_and(|(_, awaited)| awaited == revision);
                if is_awaited {
                    asks.extend(self.run());
                }
            }
            Message::Stack(key, on) => self.stack(key, on),
            Message::Card(key, card::Message::Raise) => self.next(key),
            Message::Card(key, card::Message::Spread) => self.spread(key),
            Message::Card(key, card::Message::Gallery(message)) => self.gallery(key, message),
            Message::Stepped(frame, row) => self.step(frame, row),
            Message::Sheet(markup, set) => self.sheet(markup, set),
            Message::Saved(Err(why)) => self.said.failed = Some(why),
            Message::Saved(Ok(())) => return asks,
            Message::Card(key, message) => {
                // a card that is gone by the time its message comes says nothing
                let card = self
                    .shown
                    .cards
                    .get(&key);
                let told = card.and_then(|card| card::update(&mut self.typing, key, card, message));
                match told {
                    Some(Instruction::Edit(edit)) => self.edit(&edit),
                    Some(Instruction::Keep(frame, is_kept)) => self.keep(vec![frame], is_kept),
                    Some(Instruction::Ask(ask)) => asks.push(ask),
                    None => {}
                }
            }
        }
        // after the match, as a tag that is renamed takes the name typed there
        if is_left {
            self.tags
                .update(tags::Message::Left, &self.document, None, &mut self.glass);
        }
        self.show();
        asks.extend(self.ask());
        asks.extend(self.live());
        asks.extend(self.pictures());
        asks
    }
}
