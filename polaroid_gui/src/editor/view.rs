//! The window as the editor draws it: the bar, the canvas, and a line at the foot.

use iced::widget::{column, container, mouse_area, row, stack, text};
use iced::{Center, Element, Fill, Theme, Widget};
use polaroid_edit::List;
use polaroid_iced::split;
use polaroid_iced::theme::{self, size, spacing};

use super::{Editor, Message};
use crate::card::chain::Chains;
use crate::carry::Message::{self as Carried, Moved, Released};
use crate::theme::bar;
use crate::{canvas, glass, sidebar, toolbar};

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
        // over the foot of the canvas, which reaches the foot of the window as the sidebar does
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
            },
            carry: &self.carry,
            tags: &self.tags,
            known: self
                .told
                .known
                .as_ref(),
            help: self.help,
        };
        let carry = |message| Message::Carry(message);
        let sidebar = mouse_area(sidebar::view(drawn).map(Message::Sidebar));
        let canvas = mouse_area(canvas::view(
            &self.shown,
            &self.typing,
            &self.glass,
            self.scheme,
            &self.selected,
            drawn,
            // nothing is ringed for a chip while something is carried
            self.peek
                .as_ref()
                .filter(|_| !self.carry.is_held()),
        ));
        // while something is carried, the canvas and the sidebar say that the cursor is on them
        let is_carried = self
            .carry
            .carried()
            .is_some();
        let (sidebar, canvas) = match is_carried {
            true => (
                sidebar
                    .on_enter(carry(Carried::Sidebar(true)))
                    .on_exit(carry(Carried::Sidebar(false))),
                canvas
                    .on_move(move |at| carry(Carried::Canvas(Some(at))))
                    .on_exit(carry(Carried::Canvas(None))),
            ),
            false => (sidebar, canvas),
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
                let selection = canvas::menu::SELECTION
                    .into_iter()
                    .filter(|command| self.takes(*command));
                let list = &self.shown.list;
                canvas::menu::view(at, &self.document, known, selection, list).map(Message::Menu)
            });
        let window = column![
            toolbar::view(
                self.help,
                self.mode,
                self.delay,
                self.stage(),
                self.told.held(),
                |command| self.takes(command),
                |command| self.is_on(command)
            ),
            // the crumbs are a strip over the canvas, as tall as the bar, while a group is shown
            split(
                sidebar,
                column![
                    crumbs,
                    stack![canvas, foot, menu]
                ]
            )
            .shown(
                self.sidebar
                    .is_shown
            ),
        ];
        // what is carried is drawn over the window, which hears of the cursor while the button
        // is down on something that may be carried
        let ghost = self.carry.ghost();
        let window = mouse_area(
            stack![window, ghost]
                .width(Fill)
                .height(Fill),
        );
        match self.carry.is_held() {
            true => window
                .on_move(move |at| carry(Moved(at)))
                .on_release(carry(Released))
                .boxed(),
            false => window.boxed(),
        }
    }
}
