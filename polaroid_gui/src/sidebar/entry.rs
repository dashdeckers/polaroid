//! An entry of a list of the sidebar: its grip, its arrow, its name, and its cross.

use iced::widget::{container, mouse_area, row, text};
use iced::{Center, Element, Fill, Widget, mouse};
use polaroid_core::Name;
use polaroid_iced::theme::field::Tone;
use polaroid_iced::theme::{self, size, spacing};
use polaroid_iced::{Help, Sign, field, leave, signed};

use super::{List, Message, State};

/// Returns the line of `name` in `list` as `state` has it, gripped where its list `is_ordered`.
pub fn view<'a>(
    state: &'a State,
    list: List,
    name: &'a Name,
    is_ordered: bool,
    help: Help,
) -> Element<'a, Message> {
    let is_open = state
        .open
        .contains(name);
    let grip = mouse_area(signed(Sign::Grip, false));
    let (grip, says) = match is_ordered {
        true => (
            grip.on_press(Message::Grab(name.clone()))
                .interaction(mouse::Interaction::Grab),
            "Drag it up or down onto another line of its list to take that place, which is its \
             place in the file too.",
        ),
        false => (
            grip,
            "It moves in its list while that is in the order of the file and nothing is searched.",
        ),
    };
    let named = match is_open {
        true => help.of(
            leave(named(state, name), Message::Left),
            "The name that cards and expressions use it by. Type another and press Enter to \
             rename it, wherever it is used; the border is orange until then, and red while the \
             name is empty or another's. Leaving the field shows the name again.",
        ),
        false => help.of(
            mouse_area(
                container(text(name.as_str()).size(size::TEXT))
                    .padding([spacing::XS, spacing::S])
                    .width(Fill)
                    .style(theme::container::section),
            )
            .on_double_click(Message::Toggle(name.clone())),
            "Double-click it to lay it open, to rename it.",
        ),
    };
    let line = row![
        help.of(grip, says),
        help.of(
            signed(Sign::Down, is_open).on_press(Message::Toggle(name.clone())),
            "Lays it open to rename it, or closes it.",
        ),
        named,
        help.of(
            signed(Sign::Cross, false).on_press(Message::Edit(list.put(name, None))),
            "Deletes it; what used it is left without one.",
        ),
    ]
    .spacing(spacing::XS)
    .align_y(Center);
    // while one of its list is dragged, the line the cursor is on says so
    match state
        .drag
        .as_ref()
        .filter(|_| is_ordered)
    {
        Some((_, over)) if over == name => mouse_area(container(line).style(theme::container::lit))
            .on_enter(Message::Over(name.clone()))
            .boxed(),
        Some(_) => mouse_area(line)
            .on_enter(Message::Over(name.clone()))
            .boxed(),
        None => line.boxed(),
    }
}

/// Returns the field of the name of `name`, as what is typed for it stands.
fn named<'a>(
    state: &'a State,
    name: &'a Name,
) -> impl Widget<Message> + 'a {
    let typed = state
        .typed
        .as_ref()
        .filter(|(of, text, _)| of == name && text != name.as_str());
    let (shown, tone) = match typed {
        Some((_, text, true)) => (text.as_str(), Tone::Unsaved),
        Some((_, text, false)) => (text.as_str(), Tone::Refused),
        None => (name.as_str(), Tone::Given),
    };
    field("name", shown, tone)
        .on_input(|text| Message::Typed(name.clone(), text))
        .on_submit(Message::Entered)
        .width(Fill)
}
