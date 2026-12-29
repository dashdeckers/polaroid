//! What the cursor carries: lifted off the sidebar, a chip or a slot, and let go somewhere.

use iced::widget::{container, pin, text};
use iced::{Element, Point, Vector, Widget};
use polaroid_core::Document;
use polaroid_edit::{Around, Carried, List, Onto, Place, dropped};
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
    /// The cursor moved over this place that takes what is carried. The innermost tells first.
    Over(Onto),
    /// The cursor moved to this point of the window, which is told after every place it is on.
    Moved(Point),
    /// Alt was pressed or let go: while it is held, a drop is a copy.
    Copies(bool),
    /// The button was let go on this place that takes what is carried. The innermost tells first.
    Dropped(Onto),
    /// The button was let go at this point of the board, where what is carried comes to lie.
    Canvas(Point),
    /// The button was let go where nothing takes what is carried, Escape was pressed or the
    /// window lost the focus: it goes back.
    Back,
}

/// What is pressed on or carried, and where the cursor is with it.
struct Held {
    lifted: Lifted,
    /// Where the cursor was first seen after the press.
    from: Option<Point>,
    /// Where the cursor is, once it has moved far enough to carry.
    at: Option<Point>,
    /// The innermost place that told that the cursor is on it, since the cursor moved last.
    told: Option<Onto>,
    /// The innermost place the cursor is on, which the drop would be told of.
    over: Option<Onto>,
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
            // the sidebar takes a chip off the canvas, and an entry it lists already on a line alone
            .filter(|lifted| match (onto, &lifted.carried) {
                (Onto::Line(_), _) => lifted
                    .lies
                    .is_none(),
                (Onto::Sidebar, Carried::Name(_)) => lifted
                    .lies
                    .is_some(),
                _ => true,
            })
            .and_then(|lifted| dropped(document, &self.around, &lifted.carried, onto, self.is_copy))
            .is_some()
    }

    /// Checks whether what is carried was lifted out of `place`.
    pub fn is_from(
        &self,
        place: &Place,
    ) -> bool {
        self.lifted()
            .is_some_and(
                |lifted| matches!(&lifted.carried, Carried::Held(from, ..) if from == place),
            )
    }

    /// Returns the innermost place under the cursor, which the drop would be told of.
    pub fn target(&self) -> Option<&Onto> {
        self.held
            .as_ref()?
            .over
            .as_ref()
    }

    /// Sends what is held back, as the file it was lifted from has changed. An edit told before the
    /// cursor has moved is of the press itself, as of the field it left, and ends nothing.
    pub fn lapse(&mut self) {
        self.held
            .take_if(|held| held.from.is_some());
    }

    /// Takes in what happened; at a release, returns what was carried and where it was let go,
    /// the canvas panned and zoomed to `view`.
    pub fn update(
        &mut self,
        message: Message,
        view: View,
    ) -> Option<(Lifted, Onto)> {
        match message {
            Message::Pressed(lifted) => {
                self.held = Some(Held {
                    lifted,
                    from: None,
                    at: None,
                    told: None,
                    over: None,
                });
            }
            Message::Copies(is_copy) => self.is_copy = is_copy,
            Message::Back => self.held = None,
            Message::Over(onto) => {
                self.held
                    .as_mut()?
                    .told
                    .get_or_insert(onto);
            }
            Message::Moved(point) => {
                let held = self.held.as_mut()?;
                let from = *held
                    .from
                    .get_or_insert(point);
                if held.at.is_some() || from.distance(point) > DRAG {
                    held.at = Some(point);
                }
                held.over = held.told.take();
            }
            // the first that tells of a release takes what is held, and the others find nothing
            Message::Dropped(onto) => {
                let held = self.held.take()?;
                return held
                    .at
                    .map(|_| (held.lifted, onto));
            }
            Message::Canvas(point) => {
                let held = self.held.take()?;
                let by = held.at? - held.from?;
                // a chip goes as far as the cursor went, and a new one lies where it is shown
                let at = match held.lifted.lies {
                    Some(lies) => lies + by * (1.0 / view.zoom),
                    None => view.at(point + AWAY),
                };
                let at = (at.x.round() as i64, at.y.round() as i64);
                return Some((held.lifted, Onto::Canvas(List::File, at)));
            }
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
