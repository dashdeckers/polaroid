//! The window as the editor draws it: the bar, the canvas, and what is told at the foot.

use iced::event::Status;
use iced::keyboard::key::Named;
use iced::keyboard::{self, Key};
use iced::mouse::Interaction;
use iced::widget::{column, container, mouse_area, row, stack, text};
use iced::{Bottom, Element, Event, Fill, Theme, Widget, window};
use polaroid_edit::{List, Onto};
use polaroid_iced::theme::button::tonal;
use polaroid_iced::theme::container::raised;
use polaroid_iced::theme::{self, radius, size, spacing};
use polaroid_iced::{aim, apart, hear, split, target};

use super::{Editor, Message};
use crate::card::chain::{Chains, Way};
use crate::carry::Message::{Back, Copies, Dropped, Moved};
use crate::theme::bar;
use crate::{Command, Shown, canvas, glass, sidebar, toolbar};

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
        let (sheet, pointer): (fn(&Theme) -> container::Style, _) = match foot.is_empty() {
            true => (container::transparent, Interaction::None),
            // the card that it hides takes no press, and a field still hears of one
            false => (|theme| raised(radius::S)(theme), Interaction::Idle),
        };
        // one text, always there, as iced's software drawing loses one that comes before an icon
        let foot = text(foot)
            .size(size::NOTE)
            .style(theme::text::error);
        let foot = container(foot)
            .padding([spacing::XS, spacing::S])
            .style(sheet);
        let foot = mouse_area(foot).interaction(pointer);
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
        .align_y(Bottom);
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
        let is_taken = self
            .carry
            .takes(&Onto::Sidebar, &self.document);
        let dropped = carry(Dropped(Onto::Sidebar));
        let sidebar = target(sidebar::view(drawn), None, is_taken.then_some(dropped));
        let known = self
            .told
            .known
            .as_ref();
        // an empty canvas says how to begin; a group that a plugin brings takes no block
        let Shown {
            cards, chips, list, ..
        } = &self.shown;
        let is_bare = cards.is_empty() && chips.is_empty() && list.is_own();
        let begins = is_bare.then(|| {
            let says = text("Right-click here to add a block.")
                .size(size::TITLE)
                .style(theme::text::muted);
            container(says).center(Fill)
        });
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
                    apart(stack![canvas, foot, begins])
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
            true => window.on_move(move |at| carry(Moved(at))),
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
