//! The form of an open card: a line for each field of its node's args.

mod control;
mod filler;
mod key;
mod line;
mod slot;

use std::hash::Hash;

use iced::widget::{column, container, row, text};
use iced::{Element, FillPortion, Widget};
use polaroid_core::{Document, Pointer};
use polaroid_edit::Place;
use polaroid_form::{Control, Stands};
use polaroid_iced::Help;
use polaroid_iced::theme::{self, size, spacing};

pub use self::control::{Dress, control, id, kinds, plus, shown, ticks, typed_as};
pub use self::filler::{named, tag, typed};
use self::line::line;
pub use self::slot::{handle, is_slot, kind, said, slot, target, token};
use super::{Message, chain};
use crate::{Form, Input, carry};

/// What a form is drawn with beside what it holds: what is typed into the field at a pointer
/// and no file holds, how a person chose its chains to be drawn, what the cursor carries over
/// the file, where beside it a chip has room to lie, the place a check found its node wrong
/// at, whether help shows, and the inputs whose columns are offered where one is named.
#[derive(Clone, Copy)]
pub struct Looks<'a> {
    pub typed: Option<(&'a Pointer, &'a str)>,
    pub chain: chain::Chains<'a>,
    pub carry: &'a carry::State,
    pub document: &'a Document,
    pub beside: Option<(i64, i64)>,
    pub wrong: Option<&'a Place>,
    pub help: Help,
    pub inputs: &'a [Input],
}

impl<'a> Looks<'a> {
    /// Returns the columns that a name of one is picked from: those of the one input, and none
    /// where there are several and nothing says which.
    pub fn columns(self) -> &'a [String] {
        match self.inputs {
            [input] => &input.columns,
            _ => &[],
        }
    }

    /// Returns them with their chains one step down their way, at `part` of what they draw.
    pub fn within(
        self,
        part: impl Hash,
    ) -> Self {
        Self {
            chain: self
                .chain
                .within(part),
            ..self
        }
    }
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
    let is_bare = form
        .fields
        .first()
        .is_some_and(|whole| matches!(whole.control.held(), Control::Object | Control::Tuple));
    // where only what is left out of the whole is offered, its line is the last
    let whole = form
        .lines
        .first()
        .filter(|whole| {
            is_bare
                && whole
                    .fold
                    .rest
                    .is_some()
        });
    let listed = form
        .lines
        .iter()
        .skip(usize::from(is_bare))
        .chain(whole);
    let mut lines: Vec<(usize, Vec<Element<'a, Message>>)> = Vec::new();
    for listed in listed {
        let Some(field) = form
            .fields
            .get(listed.row)
        else {
            continue;
        };
        let wrong = wrong.filter(|_| form.faulted == Some(listed.row) && !listed.is_head);
        let line = line((form, listed), place, wrong.is_some(), looks);
        let is_empty = match field.stands {
            Stands::Missing => true,
            Stands::Null => !field.may_be_null && !field.is_any,
            Stands::Given | Stands::Default(_) => false,
        };
        // the value as a whole is asked for by what is drawn above the form
        let is_empty = is_empty
            && listed.row > 0
            && !listed.is_head
            && form
                .below(listed.row)
                .is_empty();
        let says = match is_empty {
            true => Some(text("needs a value").style(theme::text::muted)),
            false => wrong.map(|wrong| text(wrong).style(theme::text::error)),
        };
        let says = says.map(|says| says.size(size::NOTE));
        // one shape with a fault and without, as a field moved in the tree is a new one
        let line = column![line, says].spacing(spacing::XXS);
        let look = &field.look;
        let wide = FillPortion(
            look.span
                .unwrap_or(1) as u16,
        );
        let line = container(line)
            .width(wide)
            .boxed();
        // a field that its schema has beside the one before it stands on that one's line
        let beside = lines
            .last_mut()
            .filter(|(depth, _)| look.is_beside && !listed.is_head && *depth == listed.depth);
        match beside {
            Some((_, beside)) => beside.push(line),
            None => lines.push((listed.depth, vec![line])),
        }
    }
    let lines = lines
        .into_iter()
        .map(|(_, line)| {
            row(line)
                .spacing(spacing::S)
                .boxed()
        });
    column(lines.collect::<Vec<_>>())
        .spacing(spacing::XS)
        .boxed()
}
