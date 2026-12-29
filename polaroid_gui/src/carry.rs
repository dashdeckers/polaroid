//! What the cursor carries: lifted off the sidebar, a chip or a slot, and let go somewhere.

use iced::widget::{container, pin, text};
use iced::{Element, Point, Vector, Widget};
use polaroid_core::Document;
use polaroid_edit::{Around, Carried, List, Onto, dropped};
use polaroid_iced::View;
use polaroid_iced::theme::{self, DRAG, font, radius, size, spacing};

use crate::theme::chip::{HEIGHT, PAD};

/// How far right of the cursor and under it what is carried is shown, so that what the cursor
/// is on stays in sight.
pub const AWAY: Vector = Vector::new(spacing::M, spacing::M);

/// What was pressed on, to be carried once the cursor has moved.
#[derive(Clone, Debug, PartialEq)]
pub struct Lifted {
    pub carried: Carried,
    /// What the cursor shows of it.
    pub text: String,
    /// Where it lies among the cards if it is a chip of the canvas, which the sidebar takes back.
    pub lies: Option<Point>,
}

/// What happens to what the cursor carries.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// The button was pressed on this.
    Pressed(Lifted),
    /// The cursor moved to this point of the window.
    Moved(Point),
    /// The cursor came onto this place that takes what is carried, or left it.
    Over(Onto, bool),
    /// The cursor is at this point of the canvas's board, or off it.
    Canvas(Option<Point>),
    /// The cursor came onto the sidebar, or left it.
    Sidebar(bool),
    /// Alt was pressed or let go: while it is held, a drop is a copy.
    Copies(bool),
    /// The button was let go.
    Released,
    /// Escape was pressed or the window lost the focus: what is carried goes back.
    Back,
}

/// What is pressed on or carried, and where the cursor is with it.
struct Held {
    lifted: Lifted,
    /// Where the cursor was first seen after the press.
    from: Option<Point>,
    /// Where the cursor is, once it has moved far enough to carry.
    at: Option<Point>,
    /// The places the cursor is on that take what is carried.
    over: Vec<Onto>,
    canvas: Option<Point>,
    is_on_sidebar: bool,
}

/// What the cursor holds, whether a drop is a copy, and what surrounds the file it is judged by.
#[derive(Default)]
pub struct State {
    held: Option<Held>,
    pub is_copy: bool,
    /// What surrounds the file, as it was when the button was pressed.
    pub around: Around,
}

impl State {
    /// Checks whether the button is down on something that may be carried.
    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }

    /// Returns what is carried, once the cursor has moved far enough with it.
    pub fn lifted(&self) -> Option<&Lifted> {
        self.held
            .as_ref()
            .filter(|held| held.at.is_some())
            .map(|held| &held.lifted)
    }

    /// Checks whether what is carried may be let go `onto` a place of `document`.
    pub fn takes(
        &self,
        onto: &Onto,
        document: &Document,
    ) -> bool {
        self.lifted()
            // a chip is taken off the canvas by the whole sidebar, and takes the place of no line
            .filter(|lifted| {
                lifted
                    .lies
                    .is_none()
                    || !matches!(onto, Onto::Line(_))
            })
            .and_then(|lifted| dropped(document, &self.around, &lifted.carried, onto, self.is_copy))
            .is_some()
    }

    /// Returns what takes the drop: the innermost of the places the cursor is on.
    pub fn target(&self) -> Option<&Onto> {
        self.held
            .as_ref()?
            .over
            .iter()
            .max_by_key(|onto| match onto {
                Onto::Slot(slot) => slot
                    .place
                    .at
                    .as_str()
                    .len(),
                _ => 0,
            })
    }

    /// Takes in what happened; at a release, returns what was carried and where it was let go,
    /// the canvas panned and zoomed to `view`.
    pub fn update(
        &mut self,
        message: Message,
        view: View,
    ) -> Option<(Lifted, Onto)> {
        let held = self.held.as_mut();
        match (message, held) {
            (Message::Pressed(lifted), _) => {
                self.held = Some(Held {
                    lifted,
                    from: None,
                    at: None,
                    over: Vec::new(),
                    canvas: None,
                    is_on_sidebar: false,
                });
            }
            (Message::Copies(is_copy), _) => self.is_copy = is_copy,
            (Message::Back, _) => self.held = None,
            (Message::Moved(point), Some(held)) => {
                let from = *held
                    .from
                    .get_or_insert(point);
                if held.at.is_some() || from.distance(point) > DRAG {
                    held.at = Some(point);
                }
            }
            (Message::Over(onto, is_over), Some(held)) => {
                held.over
                    .retain(|over| over != &onto);
                if is_over {
                    held.over.push(onto);
                }
            }
            (Message::Canvas(point), Some(held)) => held.canvas = point,
            (Message::Sidebar(is_on), Some(held)) => held.is_on_sidebar = is_on,
            (Message::Released, Some(_)) => {
                let onto = self
                    .target()
                    .cloned();
                let held = self.held.take()?;
                let by = held.at? - held.from?;
                let Lifted { carried, lies, .. } = &held.lifted;
                let is_held = matches!(carried, Carried::Held(..));
                let onto = match (onto, held.canvas, held.is_on_sidebar) {
                    (Some(onto), ..) => onto,
                    // a chip goes as far as the cursor went, and a new one lies where it is shown
                    (None, Some(point), _) => {
                        let at = match lies {
                            Some(lies) => *lies + by * (1.0 / view.zoom),
                            None => view.at(point + AWAY),
                        };
                        Onto::Canvas(List::File, (at.x.round() as i64, at.y.round() as i64))
                    }
                    // an entry that the sidebar lists already goes back
                    (None, None, true) if lies.is_some() || is_held => Onto::Sidebar,
                    _ => return None,
                };
                return Some((held.lifted, onto));
            }
            (_, None) => {}
        }
        None
    }

    /// Returns what is carried as the cursor shows it, a little away from the cursor.
    pub fn ghost<'a, Message: 'a>(&'a self) -> Element<'a, Message> {
        let held = self
            .held
            .as_ref()
            .and_then(|held| Some((held.at?, held)));
        let at = held.map_or(Point::ORIGIN, |(at, _)| at + AWAY);
        let ghost = held.map(|(_, held)| {
            let said = text(&held.lifted.text)
                .font(font::MONO)
                .size(size::TEXT);
            container(said)
                .padding([0.0, PAD])
                .center_y(HEIGHT)
                .style(theme::container::raised(radius::FULL))
        });
        pin(ghost)
            .position(at)
            .boxed()
    }
}
