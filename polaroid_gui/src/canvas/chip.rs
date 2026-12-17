//! A chip: an entry of the sidebar that lies on the canvas, closed on one line or laid open.

use iced::widget::text::Ellipsis;
use iced::widget::{column, container, mouse_area, row, scrollable, text};
use iced::{Center, Element, Fill, Rectangle, Vector, Widget};
use polaroid_core::{Name, Pointer};
use polaroid_edit::{Carried, Edit, Place, Root};
use polaroid_iced::theme::{self, font, radius, size, spacing};
use polaroid_iced::{hold, told};
use serde_json::json;

use crate::carry::{self, Lifted};
use crate::sidebar::{self, Drawn, List};
use crate::tags::{self, Carrier, Tags};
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

/// Returns the edit that lays the chip `chip` of `name` where it was moved `by`, in whole numbers.
pub fn moved(
    name: &Name,
    chip: &Chip,
    by: Vector,
) -> Edit {
    let at = chip
        .bounds
        .position()
        + by;
    let place = Place {
        root: Root::File,
        at: Pointer::from("/ui/chips").join(name.as_str()),
    };
    Edit::Put(
        place,
        Some(json!({ "x": at.x.round() as i64, "y": at.y.round() as i64 })),
    )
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
    let tags = Tags {
        state: drawn.tags,
        document,
    };
    let carrier = Carrier::Name(name.clone());
    let dots = tags::dots(&document.ui, &carrier.tags(document), &[]);
    let named = text(name.as_str()).size(size::TEXT);
    // it is carried by its face: let go on the canvas it lies there, and on a slot it is used
    let lifted = Lifted {
        carried: Carried::Name(name.clone()),
        text: name
            .as_str()
            .to_owned(),
        is_chip: true,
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
        let head = mouse_area(container(head).width(Fill))
            .on_press(lifts)
            .on_double_click(toggles);
        let open = sidebar::opened(drawn, list, name).map(Message::Sidebar);
        return container(
            column![
                head,
                hold(scrollable(open).height(Fill))
            ]
            .spacing(spacing::S),
        )
        .padding(PAD)
        .width(Fill)
        .height(Fill)
        .style(theme::container::card)
        .boxed();
    }
    let held = chip
        .is_value
        .then(|| {
            card::line(&chip.text)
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
        .on_double_click(toggles);
    // it says what it holds while the cursor rests on it, where its face does not show all of it
    let is_cut = chip.bounds.width >= tile::SIZE.width;
    let says = (!chip.is_value || is_cut).then_some(chip.text.as_str());
    tags::popped(told(face, says), tags, carrier, Message::Tags)
}
