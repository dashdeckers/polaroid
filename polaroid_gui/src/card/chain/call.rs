//! A call of a chain: on its line, or laid out, an argument to a line under its name.

use iced::widget::row;
use iced::{Center, Element, Widget};
use polaroid_edit::Place;
use polaroid_form::Control;
use polaroid_iced::theme::spacing;
use polaroid_iced::{Sign, either, signed};
use serde_json::Value;

use super::state::Message::Lay;
use super::{code, listed, picks, value};
use crate::card::Message;
use crate::card::form::{Looks, under};
use crate::{Call, Line, Part};

/// Returns the method of `call` on `line` of the expression `expr` at `place`, in the pick
/// that puts another in its place, up to the bracket of its arguments.
fn head<'a>(
    line: &'a Line,
    call: &'a Call,
    expr: &'a Value,
    place: &Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    // a method is called on what stands before its dot, and a function on nothing
    let dot = call
        .method
        .receiver
        .as_ref()
        .map(|_| code("."));
    row![
        dot,
        looks.help.of(
            picks::other(&call.method, expr, place, &line.at, looks),
            call.says,
        ),
        code("(")
    ]
    .align_y(Center)
    .boxed()
}

/// Returns the call `call` on `line` of the expression `expr` at `place` on one line: the
/// arguments its line shows, three dots where it leaves some out, and an argument that is
/// not drawn there as it is written.
pub fn on_line<'a>(
    line: &'a Line,
    call: &'a Call,
    expr: &'a Value,
    place: &Place,
    looks: Looks<'a>,
) -> Element<'a, Message> {
    let at = under(place, line.at.as_str());
    // a call is told by the name of its method and how many of that name stand before it
    let looks = looks.within((&call.method.name, call.nth));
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
                        Some(name) if !part.is_plain() => code(format!("{name}…")).boxed(),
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
    let more = (call.typed.is_none() && call.leaves).then(|| code("…").boxed());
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

/// Returns whether `call` is laid out where it has a line of its own, and nothing where the
/// room that line has says so: as a person chose, and else laid out where its line cannot
/// draw an argument it shows. A call that takes nothing is its line.
pub fn laid(
    call: &Call,
    looks: Looks<'_>,
) -> Option<bool> {
    let chain = looks
        .within((&call.method.name, call.nth))
        .chain;
    let chosen = chain
        .state
        .laid
        .get(&chain.way)
        .copied();
    let folds = call.typed.is_none() && !call.args.is_empty();
    match (folds, call.is_plain()) {
        (false, _) => Some(false),
        (true, false) => chosen.or(Some(true)),
        (true, true) => chosen,
    }
}

/// Returns the sign at the end of the line of `call` that lays it out, or folds it onto its
/// line while it `is_laid`: the arrows of a card. A call that takes nothing has none.
pub fn sign<'a>(
    call: &Call,
    is_laid: bool,
    looks: Looks<'a>,
) -> Option<Element<'a, Message>> {
    let way = looks
        .within((&call.method.name, call.nth))
        .chain
        .way;
    let (sign, says) = match is_laid {
        true => (Sign::Down, "Folds its arguments onto its line."),
        false => (
            Sign::Left,
            "Lays its arguments out under their names, one to a line.",
        ),
    };
    (call.typed.is_none() && !call.args.is_empty()).then(|| {
        let sign = signed(sign, false).on_press(Message::Chain(Lay(way, !is_laid)));
        looks
            .help
            .of(sign, says)
    })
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
    let ended = |starts: Element<'a, Message>, is_laid: bool| {
        row![
            starts,
            sign(call, is_laid, looks),
            ends()
        ]
        .spacing(spacing::XXS)
        .align_y(Center)
        .boxed()
    };
    let folded = || ended(on_line(line, call, expr, place, looks), false);
    let open = || {
        let within = looks.within((&call.method.name, call.nth));
        let args = call
            .args
            .iter()
            .filter_map(|arg| {
                let (place, looks) = (under(place, arg.at.as_str()), within.within(&arg.name));
                let whole = arg.form.part(0)?;
                Some(value::named(
                    format!("{}=", arg.name),
                    whole,
                    &place,
                    looks,
                    true,
                ))
            });
        let way = within.chain.way;
        // a call that is worked on laid out does not fold onto its line for what it comes to hold
        let chooses = move |told| match told {
            Message::Edit(_) | Message::Wrote(.., Some(_)) => Message::Laid(way, Box::new(told)),
            told => told,
        };
        value::block(
            ended(head(line, call, expr, place, within), true),
            args.collect(),
            ")",
        )
        .map(chooses)
        .boxed()
    };
    // a call its room may lay out is drawn both ways also where it is chosen laid out, so that
    // what is typed into there keeps the focus when that chooses it
    match (laid(call, looks), call.is_plain()) {
        (Some(false), _) => folded(),
        (Some(true), false) => open(),
        (chosen, _) => either(folded(), open())
            .other(chosen.is_some())
            .boxed(),
    }
}
