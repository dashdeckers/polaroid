//! An entry of a list of the sidebar: its grip, its arrow, its name, and its cross.

use iced::widget::{TextInput, column, container, mouse_area, row, text};
use iced::{Center, Element, Fill, Widget, mouse, padding};
use polaroid_core::Name;
use polaroid_edit::{Carried, Onto};
use polaroid_iced::theme::field::Tone;
use polaroid_iced::theme::{self, control, size, spacing};
use polaroid_iced::{Sign, field, leave, signed};

use super::{Drawn, List, Message, State, is_open, open};
use crate::Canvas;
use crate::carry::{self, Lifted};
use crate::tags::{self, Carrier};

/// How far what lies under the line of an entry is set in for each sign beside its name.
const INDENT: f32 = control::S + spacing::XS;

/// Returns the entry `name` of `list`: its line, which takes a name in its place where its
/// list `is_ordered`, and under it what an open one shows.
pub fn view<'a>(
    drawn: Drawn<'a>,
    list: List,
    name: &'a Name,
    is_ordered: bool,
) -> Element<'a, crate::Message> {
    let Drawn {
        state,
        document,
        help,
        ..
    } = drawn;
    let own = Carrier::Name(name.clone()).tags(document);
    let dots = tags::dots(&document.ui, &own, &[]);
    let is_open = is_open(document, name);
    let lifted = Lifted {
        carried: Carried::Name(name.clone()),
        text: name.to_string(),
        lies: None,
    };
    let grip = mouse_area(signed(Sign::Grip, false))
        .on_press(crate::Message::Carry(carry::Message::Pressed(lifted)))
        .interaction(mouse::Interaction::Grab);
    let says = match is_ordered {
        true => {
            "Drag it onto the canvas of the file to lay it there as a chip, onto a field to have \
             that use it, or onto another line of its list to take that place, which is its \
             place in the file too."
        }
        false => {
            "Drag it onto the canvas of the file to lay it there as a chip, or onto a field to \
             have that use it. It moves in its list while that is in the order of the file and \
             nothing is searched."
        }
    };
    let named = match is_open {
        true => help.of(
            leave(named(state, name), crate::Message::Sidebar(Message::Left)),
            "The name that cards and expressions use it by. Type another and press Enter to \
             rename it, wherever it is used; the border is orange until then, and the foot says \
             why a name cannot be given. Leaving the field shows the name again.",
        ),
        false => help.of(
            label(
                name.as_str(),
                match list {
                    List::Groups => crate::Message::Show(Canvas::Group(name.clone())),
                    _ => crate::Message::Sidebar(Message::Toggle(name.clone())),
                },
            ),
            match list {
                List::Groups => {
                    "Double-click it to show its nodes on the canvas. Its arrow lays it open, to \
                     rename it. Right-click it to pick its tags, each a dot at its end."
                }
                _ => {
                    "Double-click it to lay it open, to rename it. Right-click it to pick its \
                     tags, each a dot at its end."
                }
            },
        ),
    };
    let line = row![
        help.of(grip, says),
        help.of(
            signed(Sign::Down, is_open)
                .on_press(crate::Message::Sidebar(Message::Toggle(name.clone()))),
            "Lays it open to rename it, or closes it.",
        ),
        mouse_area(named).on_right_press(crate::Message::Tags(tags::Message::Pick(name.clone()))),
        dots,
        help.of(
            signed(Sign::Cross, false).on_press(crate::Message::Edit(list.put(name, None))),
            "Deletes it; what used it is left without one.",
        ),
    ]
    .spacing(spacing::XS)
    .align_y(Center);
    let under = is_open.then(|| {
        container(open::view(drawn, list, name)).padding(padding::left(2.0 * INDENT).right(INDENT))
    });
    let line = column![line, under].spacing(spacing::XS);
    // in the order of the file, the line that the cursor is on says that its place would be taken
    let onto = Onto::Line(name.clone());
    let is_over = drawn.carry.target() == Some(&onto);
    let is_taken = is_ordered
        && drawn
            .carry
            .takes(&onto, document);
    let area = mouse_area(container(line).style(theme::container::slot(is_over, false, false)));
    let over = crate::Message::Carry(carry::Message::Over(onto.clone()));
    match is_taken {
        true => area
            .on_move(move |_| over.clone())
            .on_release(crate::Message::Carry(carry::Message::Dropped(onto)))
            .boxed(),
        false => area.boxed(),
    }
}

/// Returns the name of an entry to be read, which tells `pressed` at a double press.
pub(super) fn label<'a>(
    name: &'a str,
    pressed: crate::Message,
) -> Element<'a, crate::Message> {
    let name = container(text(name).size(size::TEXT))
        .padding([spacing::XS, spacing::S])
        .width(Fill)
        .style(theme::container::section);
    mouse_area(name)
        .on_double_click(pressed)
        .boxed()
}

/// Returns the field of the name of `name`, as what is typed for it stands.
fn named<'a>(
    state: &'a State,
    name: &'a Name,
) -> TextInput<'a, crate::Message> {
    let typed = state
        .typed
        .as_ref()
        .filter(|(of, text)| of == name && text != name.as_str());
    let (shown, tone) = match typed {
        Some((_, text)) => (text.as_str(), Tone::Unsaved),
        None => (name.as_str(), Tone::Given),
    };
    field("name", shown, tone)
        .on_input(|text| crate::Message::Sidebar(Message::Typed(name.clone(), text)))
        .on_submit(crate::Message::Sidebar(Message::Entered(name.clone())))
        .width(Fill)
}
