//! What lies under the head of an open entry: the form of a value or the chain of an expression,
//! and who uses the entry.

use iced::widget::{column, text};
use iced::{Element, Widget};
use indexmap::IndexSet;
use polaroid_core::{Document, Name};
use polaroid_edit::{Around, Onto, Root, users};
use polaroid_iced::theme::{self, size, spacing};

use super::{Drawn, List, Message};
use crate::card::{self, Looks};

/// Returns what lies under the head of the open entry `name` of `list`.
pub fn view<'a>(
    drawn: Drawn<'a>,
    list: List,
    name: &'a Name,
) -> Element<'a, crate::Message> {
    let Drawn {
        state,
        document,
        help,
        ..
    } = drawn;
    let looks = Looks {
        typed: state
            .written
            .as_ref()
            .filter(|(of, ..)| of == name)
            .map(|(_, at, text)| (at, text.as_str())),
        chain: drawn
            .chain
            .within(list.at(name)),
        carry: drawn.carry,
        document,
        // an entry of the sidebar has no place for a chip to lie beside
        beside: None,
        wrong: None,
        help,
        // an entry reads no frame until a node uses it
        inputs: &[],
    };
    // a value is edited as a form of what it holds, and an expression as its chain
    let forms = match list {
        List::Values => Some(drawn.values),
        List::Expressions | List::Functions => Some(drawn.expressions),
        List::Groups => None,
    };
    let form = forms
        .and_then(|forms| forms.get(name))
        .map(|form| {
            let form = card::form(form, &list.at(name), None, looks);
            // a piece of the body of an expression, let go on it, becomes a hole of it
            let form = match list {
                List::Values | List::Groups => form,
                _ => card::form::target(form, Onto::Band(name.clone()), looks),
            };
            form.map(|message| crate::Message::Sidebar(Message::Form(name.clone(), message)))
                .boxed()
        });
    let users = text(used(document, name))
        .size(size::NOTE)
        .style(theme::text::muted);
    column![form, users]
        .spacing(spacing::XS)
        .boxed()
}

/// Says who names `name` in `document`: each node of the file by its id, and each entry by its
/// name, once.
fn used(
    document: &Document,
    name: &Name,
) -> String {
    let around = Around::default();
    let by: IndexSet<String> = users(document, name)
        .iter()
        .filter_map(|place| match (place.entry(), &place.root) {
            (None, Root::Node(spot)) => Some(
                spot.node(document, &around)?
                    .id
                    .to_string(),
            ),
            (entry, _) => entry,
        })
        .collect();
    match by.is_empty() {
        true => "used by nothing".to_owned(),
        false => format!("used by {}", Vec::from_iter(by).join(", ")),
    }
}
