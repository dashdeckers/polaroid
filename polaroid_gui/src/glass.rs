//! The glass: marks to tick, each of which rings in its colour every card that bears it.

mod mark;

use std::collections::BTreeSet;

use iced::widget::{checkbox, column, container, popover, row, rule, text};
use iced::{Center, Color, Element, Shrink, Widget};
use polaroid_core::Document;
use polaroid_iced::theme::{self, size, spacing, stroke};
use polaroid_iced::{Help, Sign, large};

pub use self::mark::{Mark, Role, listed};
use crate::Card;
use crate::tags::dot;

/// The marks that are ticked, and whether the menu of the glass is open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    ticked: BTreeSet<Mark>,
    is_open: bool,
}

/// What happens to the glass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    /// Its menu is opened, or closed.
    Open(bool),
    /// This mark is ticked, or no longer.
    Tick(Mark),
}

impl State {
    /// Takes in what happened to the glass.
    pub fn update(
        &mut self,
        message: Message,
    ) {
        match message {
            Message::Open(is_open) => self.is_open = is_open,
            Message::Tick(mark) => {
                if !self
                    .ticked
                    .remove(&mark)
                {
                    self.ticked
                        .insert(mark);
                }
            }
        }
    }

    /// Returns the colour of each ticked mark that `card` of `document` bears.
    pub fn rings(
        &self,
        card: &Card,
        document: &Document,
    ) -> Vec<Color> {
        self.ticked
            .iter()
            .filter(|mark| mark.is_on(card, document))
            .map(|mark| {
                mark.line(&document.ui)
                    .1
            })
            .collect()
    }
}

/// Returns the glass: a round button, lit while a listed mark is ticked, and over it its menu.
pub fn view<'a>(
    state: &'a State,
    document: &'a Document,
    help: Help,
) -> Element<'a, Message> {
    let marks = listed(document);
    let is_lit = marks
        .iter()
        .any(|mark| {
            state
                .ticked
                .contains(mark)
        });
    let line = |mark: Mark| {
        let (name, hue) = mark.line(&document.ui);
        let name = text(name.to_owned()).size(size::TEXT);
        let is_on = state
            .ticked
            .contains(&mark);
        let tick = checkbox(is_on).on_toggle(move |_| Message::Tick(mark.clone()));
        row![tick, dot(hue, true), name]
            .spacing(spacing::XS)
            .align_y(Center)
            .boxed()
    };
    // tags are a person's own and what a node is to a Run is not, so a line parts them
    let (tags, roles): (Vec<_>, Vec<_>) = marks
        .into_iter()
        .partition(|mark| matches!(mark, Mark::Tag(_)));
    let parts = (!tags.is_empty()).then(|| rule::horizontal(stroke::THIN).boxed());
    let lines = tags
        .into_iter()
        .map(line)
        .chain(parts)
        .chain(
            roles
                .into_iter()
                .map(line),
        );
    let menu = state
        .is_open
        .then(|| {
            let lines = column(lines)
                .spacing(spacing::XS)
                .width(Shrink);
            container(lines)
                .padding(spacing::S)
                .style(theme::container::card)
        });
    let button = large(Sign::Lens, is_lit).on_press(Message::Open(!state.is_open));
    let button = help.of(
        button,
        "The glass: tick a tag, or what a node is to a Run, and every card that bears it is \
         ringed in its colour.",
    );
    popover(button, menu)
        .position(popover::Position::Top)
        .on_close(Message::Open(false))
        .boxed()
}
