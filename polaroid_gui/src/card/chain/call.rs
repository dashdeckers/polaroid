//! A call of a chain: on its line, or laid out, an argument to a line under its name.

use iced::widget::row;
use iced::{Center, Element, Widget};
use polaroid_edit::Place;
use polaroid_form::Control;
use polaroid_iced::theme::spacing;
use polaroid_iced::{Sign, either, signed, word};
use serde_json::Value;

use super::state::Message::Lay;
use super::state::Way;
use super::{code, link, listed, picks, value};
use crate::card::Message;
use crate::card::form::{Looks, under};
use crate::{Call, Chain, Line, Part};

/// Returns the method of `call` on `line` of the expression `expr` at `place`, in the pick
/// that puts another in its place, or the pill of a function, up to the bracket of its arguments.
fn head<'a>(
    line: &'a Line,
    call: &'a Call,
    expr: &'a Value,
    place: &Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let called = match &call.method {
        Some(method) => {
            let pick = picks::other(method, expr, place, &line.at, looks);
            // a method is called on what stands before its dot, and a function on nothing
            let dot = method
                .receiver
                .as_ref()
                .map(|_| code("."));
            row![
                dot,
                looks
                    .help
                    .of(pick, call.says)
            ]
        }
        None => row![link(line, expr, place, looks)],
    };
    row![
        called.align_y(Center),
        code("(")
    ]
    .align_y(Center)
    .boxed()
}

/// Returns the call `call` on `line` of the expression `expr` at `place` on one line: the
/// arguments its line shows, three dots where it leaves some out, and an argument that is
/// not drawn there as it is written. Where the line `is_own`, a press on the dots lays it out.
pub fn on_line<'a>(
    line: &'a Line,
    call: &'a Call,
    expr: &'a Value,
    place: &Place,
    looks: Looks<'a>,
    is_own: bool,
) -> Element<'a, Message> {
    let at = under(place, line.at.as_str());
    // a call is told by the name of its method and how many of that name stand before it
    let looks = looks.within((&call.name, call.nth));
    let dots = &|| match is_own {
        true => word("…")
            .on_press(Message::Chain(Lay(looks.chain.way, true)))
            .boxed(),
        false => code("…").boxed(),
    };
    let args: Vec<_> = match (&call.typed, call.is_plain()) {
        (Some(typed), _) => vec![value::literal(
            typed, &at, looks,
        )],
        (None, true) => call
            .args
            .iter()
            .filter_map(|arg| Some((arg, arg.on_line?)))
            .flat_map(|(arg, is_named)| {
                let (place, looks) = (under(place, arg.at.as_str()), looks.within(&arg.name));
                let whole = arg.form.part(0);
                // a list is written as its items, as Python takes any number of arguments
                let parts = match whole.map(|whole| &whole.field.control) {
                    Some(Control::List(_)) if !is_named => whole.map_or_else(Vec::new, Part::parts),
                    _ => Vec::from_iter(whole),
                };
                let name = is_named.then(|| format!("{}=", arg.name));
                parts
                    .into_iter()
                    .map(move |part| match &name {
                        // an option that is set and that no line draws is three dots after its name
                        Some(name) if !part.is_plain() => row![code(name.clone()), dots()]
                            .align_y(Center)
                            .boxed(),
                        name => {
                            let name = name
                                .clone()
                                .map(|name| code(name).boxed());
                            value::drawn(name, false, part, &place, looks, false)
                        }
                    })
            })
            .collect(),
        (None, false) => vec![code(&call.written).boxed()],
    };
    let more = (call.typed.is_none() && call.leaves).then(dots);
    row![
        head(line, call, expr, place, looks),
        listed(
            args.into_iter()
                .chain(more)
        ),
        code(")")
    ]
    .align_y(Center)
    .boxed()
}

/// Returns the sign that lays out what the way of `looks` leads to, or folds it onto its line
/// while it `is_laid`: the arrows of a card, with what each says it does.
pub fn sign<'a>(
    is_laid: bool,
    looks: Looks<'a>,
    (folds, lays): (&'static str, &'static str),
) -> Element<'a, Message> {
    let (sign, says) = match is_laid {
        true => (Sign::Down, folds),
        false => (Sign::Left, lays),
    };
    let turned = Message::Chain(Lay(looks.chain.way, !is_laid));
    looks
        .help
        .of(signed(sign, false).on_press(turned), says)
}

/// Returns what is told in what is laid out this `way`, where a change chooses that laid out:
/// what is worked on does not fold onto a line for what it comes to hold.
pub fn chosen(way: Way) -> impl Fn(Message) -> Message {
    move |told| match told {
        Message::Edit(_) | Message::Wrote(.., Some(_)) | Message::Laid(..) => {
            Message::Laid(way, Box::new(told))
        }
        told => told,
    }
}

/// Returns the call `call` on `line` of the expression `expr` at `place`, which has a line of
/// its own: on that line or laid out under it, before its sign and what `ends` its line. A
/// call of which nothing else says so is laid out where its line is wider than its room, and
/// what changes it there chooses it laid out.
pub fn view<'a>(
    line: &'a Line,
    call: &'a Call,
    expr: &'a Value,
    place: &Place,
    looks: Looks<'a>,
    ends: &dyn Fn() -> Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let within = looks.within((&call.name, call.nth));
    let says = (
        "Folds its arguments onto its line.",
        "Lays its arguments out under their names, one to a line.",
    );
    let ended = |starts: Element<'a, Message>, is_laid: bool| {
        row![
            starts,
            call.folds()
                .then(|| sign(is_laid, within, says)),
            ends()
        ]
        .spacing(spacing::XXS)
        .align_y(Center)
        .boxed()
    };
    let folded = || ended(on_line(line, call, expr, place, looks, true), false);
    let open = || {
        let args = call
            .args
            .iter()
            .filter_map(|arg| {
                let (place, looks) = (under(place, arg.at.as_str()), within.within(&arg.name));
                let whole = arg.form.part(0)?;
                // where a method takes a number nothing may stand, and a socket may be left open
                let (is_cleared, puts) = match call.method {
                    Some(_) => (whole.field.is_expr, Some(Value::Null)),
                    None => (true, None),
                };
                // what may be null has a cross of its own, and so has the line of a function
                let is_bare = !whole
                    .field
                    .may_be_null
                    && whole
                        .chain()
                        .and_then(Chain::alone)
                        .is_none();
                let cross = (is_cleared && is_bare && value::is_pill(&arg.form.args))
                    .then(|| value::cross(place.clone(), puts));
                let name = format!("{}=", arg.name);
                Some(
                    row![
                        value::named(name, whole, &place, looks, true),
                        cross
                    ]
                    .spacing(spacing::XXS)
                    .align_y(Center)
                    .boxed(),
                )
            });
        value::block(
            ended(head(line, call, expr, place, within), true),
            args.collect(),
            ")",
        )
        .map(chosen(within.chain.way))
        .boxed()
    };
    // a call is as a person chose it, and else laid out where its line cannot draw an argument it
    // shows. One its room may lay out is drawn both ways also where it is chosen laid out, so
    // that what is typed into there keeps the focus when that chooses it
    match (call.folds(), within.chain.laid(), call.is_plain()) {
        (false, ..) | (true, Some(false), _) => folded(),
        (true, _, false) => open(),
        (true, chosen, true) => either(folded(), open())
            .other(chosen.is_some())
            .boxed(),
    }
}
