//! The window as the editor draws it: the bar, the canvas, and what is told at the foot.

use iced::event::Status;
use iced::keyboard::key::Named;
use iced::keyboard::{self, Key};
use iced::widget::{column, container, mouse_area, row, stack, text};
use iced::{Center, Element, Event, Fill, Theme, Widget, window};
use polaroid_edit::List;
use polaroid_iced::theme::button::tonal;
use polaroid_iced::theme::{self, size, spacing};
use polaroid_iced::{aim, apart, hear, reserve, split};

use super::{Editor, Message};
use crate::card::chain::{Chains, Way};
use crate::carry::Message::{self as Carried, Back, Copies, Moved, Released};
use crate::theme::bar;
use crate::{Command, canvas, glass, sidebar, toolbar};

impl Editor {
    /// Returns the theme of the window: the light one, or the dark one once the moon was pressed.
    pub fn theme(&self) -> Theme {
        match self.scheme.is_dark {
            true => theme::dark(),
            false => theme::light(),
        }
    }

    /// Returns the window: the canvas, and at its foot each kind of thing there is to tell, on a
    /// line of its own.
    pub fn view(&self) -> Element<'_, Message> {
        let foot = [
            self.said.run,
            self.said
                .refused
                .as_deref(),
            self.said
                .failed
                .as_deref(),
            self.lost.as_deref(),
            self.shown
                .foot
                .as_deref(),
        ];
        let foot = foot
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("\n");
        // one text, always there, as iced's software drawing loses one that comes before an icon
        let foot = text(foot)
            .size(size::NOTE)
            .style(theme::text::error);
        let glass = glass::view(&self.glass, self.help).map(Message::Glass);
        let mend = self
            .shown
            .mend
            .as_ref()
            .map(|(label, edit)| {
                let says = "Changes the file as the button says. Undo takes it back.";
                let pressed = toolbar::pill(toolbar::title(label.as_str()))
                    .style(tonal)
                    .on_press(Message::Edit(edit.clone()));
                self.help
                    .of(pressed, says)
            });
        let foot = row![
            container(foot).width(Fill),
            mend,
            glass
        ]
        .spacing(spacing::S)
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
        )
        .view(
            self.boards
                .get(&self.chosen.canvas)
                .copied(),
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
            split(
                sidebar,
                column![
                    crumbs,
                    apart(stack![
                        reserve(canvas, Command::is_reserved),
                        foot
                    ])
                ]
            )
            .shown(
                self.sidebar
                    .is_shown
            ),
        ];
        // the window hears of the cursor while the button is down on something that may be carried
        let ghost = self.carry.ghost();
        let window = mouse_area(
            stack![
                aim(window, Message::Aimed),
                self.over(),
                ghost
            ]
            .width(Fill)
            .height(Fill),
        );
        let window = match self.carry.is_held() {
            true => window
                .on_move(move |at| carry(Moved(at)))
                .on_release(carry(Released)),
            false => window,
        };
        // the keys are heard here, around all that may take one for itself
        hear(window, |event, status, is_typing| match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(held)) => {
                Some(Message::Carry(Copies(held.alt())))
            }
            Event::Window(window::Event::Unfocused) => Some(Message::Carry(Back)),
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            }) => Some(Message::Back),
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if status == Status::Ignored =>
            {
                Command::of(key, *modifiers, is_typing).map(Message::Command)
            }
            _ => None,
        })
        .boxed()
    }
}
