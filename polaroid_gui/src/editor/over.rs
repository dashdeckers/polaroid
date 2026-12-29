//! What lies open over the window at a press, one thing at a time: the menu of the canvas, a
//! picker of tags, or the menu of the glass.

use iced::widget::{bottom_right, container, mouse_area, opaque, responsive, scrollable};
use iced::{Element, Point, Renderer, Theme, Widget, padding};
use polaroid_core::Name;
use polaroid_iced::theme::{self, control, extent, spacing};

use super::{Editor, Message};
use crate::canvas::menu;
use crate::sidebar::place;
use crate::tags::{self, Carrier};
use crate::{Key, glass};

/// What lies open over the window, until the next press beside it.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Open {
    /// The menu of the canvas, which puts what is picked at this point among the cards.
    Menu(Point),
    /// The picker of the tags of this name, by its entry or by its chip.
    Entry(Name),
    /// The picker of the tags of the card of this key.
    Card(Key),
    /// The menu of the glass.
    Glass,
}

impl Editor {
    /// Returns what the picker of tags is open for; none while no picker is open, and once that
    /// is gone.
    pub(super) fn carrier(&self) -> Option<Carrier> {
        match self.open.as_ref()? {
            Open::Menu(_) | Open::Glass => None,
            Open::Entry(name) => place(&self.document, name).map(|_| Carrier::Name(name.clone())),
            Open::Card(key) => {
                let card = self
                    .shown
                    .cards
                    .get(key)?;
                Some(Carrier::Node(card.spot.clone()))
            }
        }
    }

    /// Returns what lies open over the window: the menu of the glass over its button, and all
    /// else with its corner at the point of the press that opened it. A press beside it closes it
    /// and does nothing else.
    pub(super) fn over(&self) -> Option<Element<'_, Message>> {
        let (at, document) = (self.aimed, &self.document);
        let layer = match self.open.as_ref()? {
            Open::Menu(_) => {
                let known = self
                    .told
                    .known
                    .as_ref();
                let takes = |command| self.takes(command);
                menu::view(at, document, known, takes, &self.shown.list).boxed()
            }
            Open::Glass => {
                let menu = glass::menu(&self.glass, document).map(Message::Glass);
                // their right edges in line
                let beside = padding::all(spacing::S).bottom(spacing::S + control::M);
                bottom_right(sheet(menu))
                    .padding(beside)
                    .boxed()
            }
            Open::Entry(_) | Open::Card(_) => {
                let carrier = self.carrier()?;
                // it has its width in the window, and the room of a few tags, whatever it lists
                responsive(move |window| {
                    let picker = tags::picker(&self.tags, document, &carrier).map(Message::Tags);
                    let left = f32::min(at.x, window.width - extent::S - 3.0 * spacing::S).max(0.0);
                    let top = f32::min(at.y, window.height - extent::M).max(0.0);
                    container(sheet(picker)).padding(
                        padding::all(spacing::S)
                            .left(left)
                            .top(top),
                    )
                })
                .boxed()
            }
        };
        Some(
            mouse_area(layer)
                .on_press(Message::Back)
                .boxed(),
        )
    }
}

/// Returns the sheet that `lines` lie on, which scrolls them where they are taller than its room.
fn sheet<'a>(lines: impl Widget<Message, Theme, Renderer> + 'a) -> Element<'a, Message> {
    let lines = container(scrollable(lines).spacing(spacing::XS))
        .padding(spacing::S)
        .style(theme::container::card);
    opaque(lines)
        .capture_scroll(true)
        .boxed()
}
