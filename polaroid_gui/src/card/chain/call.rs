//! A call of a chain: on its line while its arguments are plain, or laid out, one to a line.

use iced::widget::{button, mouse_area, row};
use iced::{Center, Element, Widget};
use polaroid_chain::before;
use polaroid_edit::Place;
use polaroid_form::{Control, Field};
use polaroid_iced::theme;
use serde_json::Value;

use super::state::Message::Toggle;
use super::{code, listed, picks, value};
use crate::card::Message;
use crate::card::form::{Looks, under};
use crate::{Call, Line};

/// Returns the call `call` on `line` of the expression `expr` at `place`.
pub fn view<'a>(
    line: &'a Line,
    call: &'a Call,
    expr: &'a Value,
    place: &Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let at = under(place, line.at.as_str());
    // a call is told by the name of its method and how many of that name stand before it
    let looks = looks.within((&call.method.name, call.nth));
    let toggle = Message::Chain(Toggle(looks.chain.way));
    // a double press on what is only read folds the call onto its line, or lays it out
    let folds = |read: &'a str| {
        mouse_area(code(read))
            .on_double_click(toggle.clone())
            .boxed()
    };
    let head = row![
        code(before(&call.method)),
        looks.help.of(
            picks::other(&call.method, expr, place, &line.at, looks),
            call.says,
        ),
        folds("(")
    ]
    .align_y(Center);
    let is_laid = call.typed.is_none()
        && !call.args.is_empty()
        && looks
            .chain
            .state
            .toggled
            .contains(&looks.chain.way)
            == call.is_plain();
    if is_laid {
        let args = call
            .args
            .iter()
            .map(|arg| {
                let (place, looks) = (under(place, arg.at.as_str()), looks.within(&arg.name));
                value::laid(Some(&arg.name), &arg.form, 0, &place, looks)
            });
        return value::block(head.boxed(), args.collect(), Some(")"));
    }
    let args: Vec<_> = match (&call.typed, call.is_plain()) {
        (Some(typed), _) => vec![value::literal(
            typed, &at, looks,
        )],
        (None, true) => call
            .args
            .iter()
            .take(call.shown)
            .flat_map(|arg| {
                let (place, looks) = (under(place, arg.at.as_str()), looks.within(&arg.name));
                // a list is written as its items, as Python takes any number of arguments
                let rows = match arg.form.fields[..] {
                    [
                        Field {
                            control: Control::List(_),
                            ..
                        },
                        ..,
                    ] => arg.form.parts(0),
                    _ => vec![0],
                };
                rows.into_iter()
                    .map(move |row| value::view(&arg.form, row, &place, looks))
            })
            .collect(),
        (None, false) => vec![folds(&call.written)],
    };
    let more = (call.typed.is_none() && call.leaves).then(|| {
        let more = button(code("…"))
            .padding(0)
            .style(theme::button::icon)
            .on_press(toggle.clone());
        looks.help.of(
            more,
            "It takes more than its line shows: press to lay all of it out.",
        )
    });
    row![
        head,
        listed(
            args.into_iter()
                .chain(more)
        ),
        folds(")")
    ]
    .align_y(Center)
    .boxed()
}
