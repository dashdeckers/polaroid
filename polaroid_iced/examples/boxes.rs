//! A window of 300 plain boxes on a board, wired in a chain: the toolkit to try by hand.

use iced::widget::{button, column, container, row, text};
use iced::{Element, Fill, Point, Rectangle, Size, Task, Vector, Widget};
use polaroid_iced::theme::{self, LIGHT, spacing};
use polaroid_iced::{Asked, Heading, Told, View, Wire, board, card, table};

/// How many boxes there are, how many in a row, and the side of one and the room around it.
const BOXES: usize = 300;
const ACROSS: usize = 20;
const SIDE: f32 = 140.0;
const APART: f32 = 220.0;

/// Runs the window.
fn main() -> iced::Result {
    iced::application(Boxes::new, Boxes::update, Boxes::view)
        .settings(theme::settings())
        .theme(|_: &Boxes| theme::light())
        .run()
}

/// Where each box lies, which are selected, the wires between them, the view they are shown
/// from, and what the table in the first box asked for last.
struct Boxes {
    places: Vec<Rectangle>,
    selected: Vec<usize>,
    wires: Vec<Wire<usize>>,
    view: Option<View>,
    asked: Option<Asked>,
}

#[derive(Debug, Clone)]
enum Message {
    Moved(usize, Vector),
    Resized(usize, Size),
    Selected(Vec<usize>),
    Wired(Wire<usize>),
    Unwired(usize, usize),
    Viewed(View),
    Table(Asked),
    Fit,
}

impl Boxes {
    /// Returns the boxes in a grid, each wired to the next.
    fn new() -> Self {
        let place = |key: usize| {
            let corner = Point::new((key % ACROSS) as f32 * APART, (key / ACROSS) as f32 * APART);
            Rectangle::new(corner, Size::new(SIDE, SIDE))
        };
        let wire = |key: usize| Wire {
            from: (key, 0),
            to: (key + 1, 0),
        };
        Self {
            places: Vec::from_iter((0..BOXES).map(place)),
            selected: Vec::new(),
            wires: Vec::from_iter((0..BOXES - 1).map(wire)),
            view: Some(View::default()),
            asked: None,
        }
    }

    /// Does what the board told, as a window does it to its file.
    fn update(
        &mut self,
        message: Message,
    ) -> Task<Message> {
        match message {
            Message::Moved(key, by) => {
                // the selected boxes go along with one of them
                let together = self
                    .selected
                    .contains(&key);
                let moved = self
                    .places
                    .iter_mut()
                    .enumerate()
                    .filter(|(index, _)| {
                        *index == key
                            || together
                                && self
                                    .selected
                                    .contains(index)
                    });
                for (_, place) in moved {
                    *place += by;
                }
            }
            Message::Resized(key, size) => {
                if let Some(place) = self
                    .places
                    .get_mut(key)
                {
                    *place = Rectangle::new(place.position(), size);
                }
            }
            Message::Selected(selected) => self.selected = selected,
            Message::Wired(wire) => {
                // an input takes one wire
                self.wires
                    .retain(|other| other.to != wire.to);
                self.wires
                    .push(wire);
            }
            Message::Unwired(key, input) => self
                .wires
                .retain(|wire| wire.to != (key, input)),
            Message::Viewed(view) => self.view = Some(view),
            Message::Table(asked) => self.asked = Some(asked),
            Message::Fit => self.view = None,
        }
        Task::none()
    }

    /// Returns a line of what the board told last over the board itself.
    fn view(&self) -> impl Widget<Message> + '_ {
        let rings = [
            None,
            Some(LIGHT.primary.color),
            Some(LIGHT.error.color),
        ];
        let cards = self
            .places
            .iter()
            .enumerate()
            .map(|(key, place)| {
                card(key, *place)
                    .inputs([SIDE / 2.0])
                    .outputs([SIDE / 2.0])
                    .resizable(Size::new(SIDE, SIDE))
                    .ring(
                        rings
                            .get(key % 7)
                            .copied()
                            .flatten(),
                    )
                    .selected(
                        self.selected
                            .contains(&key),
                    )
            });
        let content = |&key: &usize| {
            let held: Element<'_, Message> = match key {
                // the first box holds a table of a million rows
                0 => {
                    let headings = ["a", "b", "c"].map(|name| Heading {
                        name,
                        kind: "text",
                        is_numeric: false,
                    });
                    let rows =
                        table(headings.into()).rows(1_000_000, 0..1_000_000, |row, column| {
                            Some(format!("{row}:{column}"))
                        });
                    rows.map(Message::Table)
                        .boxed()
                }
                _ => text!("box {key}").boxed(),
            };
            container(held)
                .padding(spacing::S)
                .width(Fill)
                .height(Fill)
                .style(theme::container::card)
                .boxed()
        };
        let tells = |told| match told {
            Told::Moved(key, by) => Some(Message::Moved(key, by)),
            Told::Resized(key, size) => Some(Message::Resized(key, size)),
            Told::Selected(keys) => Some(Message::Selected(keys)),
            Told::Wired(wire) => Some(Message::Wired(wire)),
            Told::Unwired(key, input) => Some(Message::Unwired(key, input)),
            Told::Viewed(view) => Some(Message::Viewed(view)),
            _ => None,
        };
        let boxes = board(cards, content, tells)
            .view(self.view)
            .wires(
                self.wires
                    .iter()
                    .cloned(),
            );
        let told = text!(
            "{BOXES} boxes, {} selected, zoomed {:.2}, the table asked {:?}",
            self.selected.len(),
            self.view
                .unwrap_or_default()
                .zoom,
            self.asked
        );
        let head = row![
            button("Show all").on_press(Message::Fit),
            told
        ]
        .spacing(spacing::M)
        .padding(spacing::S)
        .align_y(iced::Center);
        column![head, boxes]
    }
}
