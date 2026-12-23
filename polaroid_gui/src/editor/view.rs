//! The window as the editor draws it: the bar, the canvas, and a line at the foot.

use iced::widget::{column, container, mouse_area, row, stack, text};
use iced::{Center, Element, Fill, Theme, Widget};
use polaroid_edit::List;
use polaroid_iced::theme::{self, size, spacing};
use polaroid_iced::{apart, reserve, split};

use super::{Editor, Message};
use crate::card::chain::{Chains, Way};
use crate::carry::Message::{self as Carried, Moved, Released};
use crate::theme::bar;
use crate::{Command, canvas, glass, history, sidebar, toolbar};

impl Editor {
    /// Returns the theme of the window: the light one, or the dark one once the moon was pressed.
    pub fn theme(&self) -> Theme {
        match self.scheme.is_dark {
            true => theme::dark(),
            false => theme::light(),
        }
    }

    /// Returns the window: the canvas, over a line for the latest thing to tell of the file.
    pub fn view(&self) -> Element<'_, Message> {
        let foot = [
            &self.said,
            &self.lost,
            &self.shown.foot,
        ]
        .into_iter()
        .find_map(Option::as_deref);
        let foot = text(foot.unwrap_or_default())
            .size(size::NOTE)
            .style(theme::text::error);
        let glass = glass::view(&self.glass, &self.document, self.help).map(Message::Glass);
        let foot = row![
            container(foot).width(Fill),
            glass
        ]
        .padding(spacing::S)
        .align_y(Center);
        let foot = container(foot).align_bottom(Fill);
        let drawn = sidebar::Drawn {
            state: &self.sidebar,
            document: &self.document,
            values: &self.shown.values,
            expressions: &self
                .shown
                .expressions,
            chain: Chains {
                state: &self.chain,
                methods: &self.told.methods,
                offers: &self.told.offers,
                way: Way::default(),
            },
            carry: &self.carry,
            tags: &self.tags,
            known: self
                .told
                .known
                .as_ref(),
            clipboard: &self.clipboard,
            help: self.help,
        };
        let carry = |message| Message::Carry(message);
        let sidebar = mouse_area(sidebar::view(drawn).map(Message::Sidebar));
        let canvas = canvas::view(
            &self.shown,
            &self.typing,
            &self.glass,
            self.scheme,
            &self.selected,
            drawn,
            self.peek
                .as_ref()
                .filter(|_| !self.carry.is_held()),
        );
        let sidebar = match self.carry.carried() {
            Some(_) => sidebar
                .on_enter(carry(Carried::Sidebar(true)))
                .on_exit(carry(Carried::Sidebar(false))),
            None => sidebar,
        };
        let known = self
            .told
            .known
            .as_ref();
        // why the holes of the group shown cannot be told is said beside the way to it
        let holes = match &self.shown.list {
            List::File => None,
            List::Group(name) | List::Library(name) => self
                .told
                .check
                .as_ref()
                .and_then(|check| {
                    check
                        .holes
                        .get(name)
                }),
        };
        let fault = holes.and_then(|holes| holes.as_ref().err());
        let crumbs = canvas::crumbs::view(
            &self.chosen.canvas,
            &self.document,
            known,
            self.file.stem(),
            fault.map(ToString::to_string),
            self.help,
        )
        .map(|crumbs| {
            container(crumbs)
                .padding([0.0, spacing::S])
                .center_y(bar::HEIGHT)
        });
        let menu = self
            .menu
            .map(|(at, _)| {
                let takes = |command| self.takes(command);
                let list = &self.shown.list;
                canvas::menu::view(at, &self.document, known, takes, list).map(Message::Menu)
            });
        let history = self
            .history
            .is_shown
            .then(|| {
                let panel = history::view(&self.history, &self.document, self.scheme, self.help);
                // no field of it takes a step of undo for its own, nor the keys of Run for Enter
                reserve(panel, |key, modifiers| {
                    Command::steps(key, modifiers)
                        || Command::of(key, modifiers) == Some(Command::Run)
                })
                .map(Message::History)
            });
        let main = split(
            sidebar,
            column![
                crumbs,
                apart(stack![
                    reserve(canvas, Command::steps),
                    foot,
                    menu
                ])
            ],
        )
        .shown(
            self.sidebar
                .is_shown,
        );
        let window = column![
            toolbar::view(
                self.help,
                self.mode,
                (self.delay, self.rate(), self.took()),
                self.stage(),
                self.told.held(),
                |command| self.takes(command),
                |command| self.is_on(command)
            ),
            split(history, main)
                .right()
                .shown(
                    self.history
                        .is_shown
                ),
        ];
        // the window hears of the cursor while the button is down on something that may be carried
        let ghost = self.carry.ghost();
        let window = mouse_area(
            stack![window, ghost]
                .width(Fill)
                .height(Fill),
        );
        let window = match self.carry.is_held() {
            true => window
                .on_move(move |at| carry(Moved(at)))
                .on_release(carry(Released)),
            false => window,
        };
        window.boxed()
    }
}
