//! A chip: an entry of the sidebar that lies on the canvas, closed on one line or laid open.

use iced::widget::text::Ellipsis;
use iced::widget::{column, container, mouse_area, opaque, row, scrollable};
use iced::{Center, Element, Fill, Length, Rectangle, Widget};
use polaroid_core::Name;
use polaroid_edit::Carried;
use polaroid_iced::theme::{self, font, radius, size, spacing};
use polaroid_iced::{pressed, told, width_of};

use crate::carry::{self, Lifted};
use crate::sidebar::{self, Drawn, List};
use crate::tags::{self, Carrier};
use crate::theme::chip::{GAP, OPEN, PAD};
use crate::theme::tile;
use crate::{Chip, Message, card};

/// Returns where `chip` lies: closed, as wide as what it shows, and laid open, as large as an
/// open entry is given on the canvas.
pub fn bounds(
    chip: &Chip,
    is_open: bool,
) -> Rectangle {
    let at = chip
        .bounds
        .position();
    match is_open {
        true => Rectangle::new(at, OPEN),
        false => chip.bounds,
    }
}

/// Returns the chip `chip` of `name`: an expression as a pill of its name and a value as a tile
/// of its name and what it holds, or laid open, its name over what the sidebar shows of it.
pub fn view<'a>(
    name: &'a Name,
    chip: &'a Chip,
    is_open: bool,
    drawn: Drawn<'a>,
) -> Element<'a, Message> {
    let document = drawn.document;
    let own = Carrier::Name(name.clone()).tags(document);
    let dots = tags::dots(&document.ui, &own, &[]);
    let is_cut = chip.bounds.width >= tile::SIZE.width;
    // where its face does not hold all of it, a name gives way to what stands beside it
    let gives = match is_open || is_cut {
        true => Length::Fit.stack(Fill.max(0.0)),
        false => Length::Fit,
    };
    let named = card::line(name.as_str())
        .size(size::TEXT)
        .width(gives)
        .ellipsis(Ellipsis::Middle);
    // it is carried by its face: let go on the canvas it lies there, and on a slot it is used
    let lifted = Lifted {
        carried: Carried::Name(name.clone()),
        text: name
            .as_str()
            .to_owned(),
        lies: Some(
            chip.bounds
                .position(),
        ),
    };
    let lifts = Message::Carry(carry::Message::Pressed(lifted));
    let toggles = Message::Sidebar(sidebar::Message::Toggle(name.clone()));
    if is_open {
        let list = match chip.is_value {
            true => List::Values,
            false => List::Expressions,
        };
        // laid open, its head is its face
        let head = row![named.font(font::BOLD), dots]
            .spacing(GAP)
            .align_y(Center);
        let head = pressed(container(head).width(Fill), lifts, toggles);
        let open = sidebar::opened(drawn, list, name);
        // a press and a wheel on its form are the form's, as on the lines of a card laid open
        let open = opaque(scrollable(open).height(Fill)).capture_scroll(true);
        return container(column![head, open].spacing(spacing::S))
            .padding(PAD)
            .width(Fill)
            .height(Fill)
            .style(theme::container::card)
            .boxed();
    }
    // of two that give way each has half, so a value of less than that gives none
    let is_long = width_of(&chip.text, size::TEXT, font::MONO) > tile::SIZE.width / 2.0;
    let held = chip
        .is_value
        .then(|| {
            card::line(&chip.text)
                .width([Length::Fit, gives][usize::from(is_long)])
                .font(font::MONO)
                .size(size::TEXT)
                .style(theme::text::muted)
                .ellipsis(Ellipsis::End)
        });
    let corner = match chip.is_value {
        true => radius::S,
        false => radius::FULL,
    };
    let face = container(
        row![named, held, dots]
            .spacing(GAP)
            .align_y(Center),
    )
    .padding([0.0, PAD])
    .center_y(Fill)
    .width(Fill)
    .style(theme::container::raised(corner));
    let face = mouse_area(face)
        .on_enter(Message::Peek(Some(name.clone())))
        .on_exit(Message::Peek(None))
        .on_press(lifts)
        .on_double_click(toggles)
        .on_right_press(Message::Tags(tags::Message::Pick(name.clone())));
    // it says what it holds while the cursor rests on it, where its face does not show all of it
    let says = (!chip.is_value || is_cut).then_some(chip.text.as_str());
    told(face, says)
}
