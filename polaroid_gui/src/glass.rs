//! The glass: marks to tick, each of which rings in its colour every card that bears it.

mod mark;

use std::collections::BTreeSet;

use iced::widget::{column, rule};
use iced::{Color, Element, Widget};
use polaroid_core::Document;
use polaroid_iced::theme::button::selected;
use polaroid_iced::theme::{extent, spacing, stroke};
use polaroid_iced::{Help, Sign, large};

pub use self::mark::{Mark, Role, listed};
use crate::Card;
use crate::tags::tick;

/// The marks that are ticked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    ticked: BTreeSet<Mark>,
}

/// What happens to the glass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    /// The glass was pressed, for its menu: the editor's to open.
    Open,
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
            Message::Open => {}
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

    /// Has the tick of the tag `old`, where it has one, be that of `new`, which it is named.
    pub(crate) fn rename(
        &mut self,
        old: String,
        new: &str,
    ) {
        if self
            .ticked
            .remove(&Mark::Tag(old))
        {
            self.ticked
                .insert(Mark::Tag(new.to_owned()));
        }
    }

    /// Drops the tick of each mark that is not listed for `document`: of a tag nothing carries.
    pub(crate) fn follow(
        &mut self,
        document: &Document,
    ) {
        let listed = listed(document);
        self.ticked
            .retain(|mark| listed.contains(mark));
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

/// Returns the glass: a round button, lit while a mark is ticked, which opens its menu.
pub fn view<'a>(
    state: &'a State,
    help: Help,
) -> Element<'a, Message> {
    let is_lit = !state
        .ticked
        .is_empty();
    help.of(
        large(Sign::Lens, is_lit)
            .style(selected(is_lit))
            .on_press(Message::Open),
        "The glass: tick a tag, or what a node is to a Run, and every card that bears it is \
         ringed in its colour.",
    )
}

/// Returns the menu of the glass: a line to tick for each mark listed.
pub fn menu<'a>(
    state: &'a State,
    document: &'a Document,
) -> Element<'a, Message> {
    let line = |mark: Mark| {
        let (name, hue) = mark.line(&document.ui);
        let is_on = state
            .ticked
            .contains(&mark);
        tick(is_on, hue, name.to_owned(), Message::Tick(mark))
    };
    // tags are a person's own and what a node is to a Run is not, so a line parts them
    let (tags, roles): (Vec<_>, Vec<_>) = listed(document)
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
    column(lines)
        .spacing(spacing::XS)
        .width(extent::S)
        .boxed()
}
