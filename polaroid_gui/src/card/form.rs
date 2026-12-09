//! The form of an open card: a line for each field of its node's args.

mod control;
mod filler;
mod line;
mod slot;

use std::collections::HashSet;

use iced::widget::{column, text};
use iced::{Element, Widget};
use polaroid_core::{Document, Pointer};
use polaroid_edit::Place;
use polaroid_form::Control;
use polaroid_iced::Help;
use polaroid_iced::theme::{self, size, spacing};

pub use self::control::control;
pub use self::filler::{filler, named, tag, typed};
use self::line::line;
pub use self::slot::{handle, is_lit, kind, said, slot, target, token};
use super::{Message, chain};
use crate::{Form, carry};

/// What a form is drawn with beside what it holds: what is typed into the field at a pointer
/// and no file holds, how a person chose its chains to be drawn, what the cursor carries over
/// the file, where beside it a chip has room to lie, and whether help shows.
#[derive(Clone, Copy)]
pub struct Looks<'a> {
    pub typed: Option<(&'a Pointer, &'a str)>,
    pub chain: chain::Chains<'a>,
    pub carry: &'a carry::State,
    pub document: &'a Document,
    pub beside: Option<(i64, i64)>,
    pub help: Help,
}

/// Returns the place that lies `at` under `place`.
pub fn under(
    place: &Place,
    at: &str,
) -> Place {
    Place {
        root: place.root.clone(),
        at: format!("{}{at}", place.at.as_str())
            .as_str()
            .into(),
    }
}

/// Returns the lines of `form`, whose value lies at `place` in the file: one for each field
/// that is shown, and what is `wrong` with it under the line it is about.
pub fn form<'a>(
    form: &'a Form,
    place: &Place,
    wrong: Option<&'a str>,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let lists: HashSet<&str> = form
        .fields
        .iter()
        .filter(|field| matches!(field.control.held(), Control::List(_)))
        .map(|field| field.at.as_str())
        .collect();
    let is_bare = form
        .fields
        .first()
        .is_some_and(|whole| matches!(whole.control.held(), Control::Object | Control::Tuple));
    // the value as a whole has a line where something is drawn for it; where only what is left
    // out of it is offered, that line is the last
    let whole = form
        .lines
        .first()
        .filter(|(_, fold)| is_bare && fold.rest.is_some());
    let lines = form
        .lines
        .iter()
        .skip(usize::from(is_bare))
        .chain(whole)
        .filter_map(|&(row, fold)| {
            let field = form
                .fields
                .get(row)?;
            let wrong = wrong.filter(|_| form.faulted == Some(row));
            let above = field
                .at
                .as_str()
                .rsplit_once('/')
                .map_or("", |(above, _)| above);
            let place = under(place, field.at.as_str());
            let is_item = lists.contains(above);
            let line = line((form, row), place, (is_item, wrong.is_some()), fold, looks)?;
            Some(match wrong {
                Some(wrong) => column![
                    line,
                    text(wrong)
                        .size(size::NOTE)
                        .style(theme::text::error)
                ]
                .spacing(spacing::XXS)
                .boxed(),
                None => line,
            })
        });
    column(lines.collect::<Vec<_>>())
        .spacing(spacing::XS)
        .boxed()
}
