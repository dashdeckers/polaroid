//! A call of a chain: on its line while its arguments are plain, or laid out, one to a line.

use iced::widget::{button, column, container, mouse_area, row};
use iced::{Center, Element, Widget, padding};
use polaroid_chain::{before, literal_of};
use polaroid_edit::Place;
use polaroid_form::Control;
use polaroid_iced::theme::{self, spacing};
use serde_json::{Value, json};

use super::state::Message::Toggle;
use super::{code, picks};
use crate::card::Message;
use crate::card::form::{Looks, control, form, handle, kind, said, slot, typed, under};
use crate::{Arg, Call, Line};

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
            .map(|arg| laid(arg, under(place, arg.at.as_str()), looks.within(&arg.name)));
        return column![
            head,
            container(column(args).spacing(spacing::XXS)).padding(padding::left(spacing::M)),
            folds(")")
        ]
        .spacing(spacing::XXS)
        .boxed();
    }
    let args: Vec<_> = match (&call.typed, call.is_plain()) {
        (Some(typed), _) => vec![literal(typed, &at, looks)],
        (None, true) => call
            .args
            .iter()
            .take(call.shown)
            .map(|arg| plain(arg, under(place, arg.at.as_str()), looks.within(&arg.name)))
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
        row(args)
            .spacing(spacing::XS)
            .align_y(Center),
        more,
        folds(")")
    ]
    .align_y(Center)
    .boxed()
}

/// Returns the field of the plain literal at `place`, which reads `typed` as Python writes it.
fn literal<'a>(
    typed_in: &'a str,
    place: &Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    typed(typed_in, under(place, "/Literal"), looks, literal_of)
}

/// Returns the argument `arg`, which lies at `place`, as it is drawn on the line of its call.
fn plain<'a>(
    arg: &'a Arg,
    place: Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let form = &arg.form;
    let Some(field) = form.fields.first() else {
        return code("").boxed();
    };
    let looks = looks.within(&field.at);
    let line = form
        .chains
        .get(&field.at)
        .and_then(|chain| chain.lines.first());
    let call = line.and_then(|line| {
        Some((
            line,
            line.call
                .as_ref()?
                .typed
                .as_ref()?,
        ))
    });
    let drawn = match (call, line, field.control.held()) {
        // a literal is typed bare, as Python takes it for an expression
        (Some((_, typed)), ..) => literal(typed, &place, looks),
        (None, Some(line), _) => super::link(line, &form.args, &place, looks),
        (None, None, Control::Text(_)) => {
            let held = form
                .args
                .as_str()
                .unwrap_or_default();
            // text stands in quotes, as Python writes it
            row![
                code("\""),
                typed(held, place.clone(), looks, |text| json!(text)),
                code("\"")
            ]
            .align_y(Center)
            .boxed()
        }
        (None, None, _) => control(form, field, place.clone(), looks, false),
    };
    // on its line an argument has no name, so what is typed there says what it is for
    let says = match (call, line) {
        (None, Some(_)) => None,
        _ => field
            .help
            .as_deref(),
    };
    looks
        .help
        .of(slot(drawn, &place, kind(field.is_expr), looks), says)
}

/// Returns the argument `arg`, which lies at `place`, on a line of its own after its name.
fn laid<'a>(
    arg: &'a Arg,
    place: Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let first = arg
        .form
        .fields
        .first();
    let name = looks.help.of(
        code(format!("{}=", arg.name)),
        first.and_then(|field| {
            field
                .help
                .as_deref()
        }),
    );
    // what an argument holds is lifted out of it by its name
    let name = match (&arg.form.args, first) {
        (Value::Null, _) | (_, None) => name,
        (held, Some(field)) => handle(name, &place, kind(field.is_expr), said(held, true, looks)),
    };
    match arg.is_plain() {
        true => row![name, plain(arg, place, looks)]
            .spacing(spacing::XS)
            .align_y(Center)
            .boxed(),
        false => column![
            name,
            container(form(&arg.form, &place, None, looks)).padding(padding::left(spacing::M))
        ]
        .spacing(spacing::XS)
        .boxed(),
    }
}
