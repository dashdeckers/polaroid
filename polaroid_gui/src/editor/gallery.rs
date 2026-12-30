//! The galleries: the row each shows, the one that plays, and the figures asked of the runner.

use std::time::Duration;

use polaroid_core::FrameId;
use polaroid_work::Ask;

use super::Editor;
use crate::card::gallery::Message;
use crate::card::room;
use crate::theme::card::FIGURE;
use crate::{Gallery, Key};

/// How long a gallery that plays shows a figure before it steps.
pub const PACE: Duration = Duration::from_millis(700);

impl Editor {
    /// Returns the gallery of the card of `key`, if it is laid open and has one.
    fn hung(
        &self,
        key: Key,
    ) -> Option<&Gallery> {
        self.shown
            .cards
            .get(&key)?
            .gallery
            .as_ref()
    }

    /// Takes in what happened on the gallery of the card of `key`.
    pub(super) fn gallery(
        &mut self,
        key: Key,
        message: Message,
    ) {
        let Some((frame, shown)) = self
            .hung(key)
            .map(|gallery| {
                let frame = gallery
                    .frame
                    .clone();
                (frame, gallery.row)
            })
        else {
            return;
        };
        let chosen = &mut self.chosen;
        match message {
            Message::Row(row) => drop(
                chosen
                    .rows
                    .insert(frame, row),
            ),
            Message::Play(is_on) => chosen.playing = is_on.then_some(frame),
            // the program asks where, and writes `figure` there
            Message::Save => {}
            over => self.zoom(frame, shown, over),
        }
    }

    /// Returns the figure that the gallery of the card of `key` shows, as the bytes it came
    /// as, and a name for its file: the id of its node, its row and what the bytes are.
    pub fn figure(
        &self,
        key: Key,
    ) -> Option<(String, Vec<u8>)> {
        let gallery = self.hung(key)?;
        let held = (
            gallery
                .frame
                .clone(),
            gallery.row,
        );
        let (picture, bytes) = self
            .told
            .pictures
            .get(&held)?
            .picture
            .as_ref()
            .ok()?;
        let name = format!("{}-{}.{}", held.0.node, held.1 + 1, picture.kind());
        Some((name, bytes.clone()))
    }

    /// Returns the frame and the row of the gallery that plays, once the figure of that row
    /// came or is said not to be drawn: what it steps from after `PACE`.
    pub fn steps(&self) -> Option<(FrameId, usize)> {
        let playing = self
            .chosen
            .playing
            .as_ref()?;
        let mut shown = self
            .shown
            .cards
            .values()
            .filter_map(|card| {
                card.gallery
                    .as_ref()
            });
        let gallery = shown.find(|gallery| gallery.frame == *playing)?;
        let is_come = gallery
            .picture
            .is_some()
            && !gallery.is_old;
        is_come.then(|| {
            (
                gallery
                    .frame
                    .clone(),
                gallery.row,
            )
        })
    }

    /// Shows the row after `row` in the gallery of `frame`, the first after the last, if it
    /// plays and shows that row still.
    pub(super) fn step(
        &mut self,
        frame: FrameId,
        row: usize,
    ) {
        let rows = self
            .steps()
            .filter(|steps| *steps == (frame.clone(), row))
            .and_then(|_| {
                self.told
                    .collected
                    .as_ref()?
                    .frames
                    .get(&frame)?
                    .as_ref()
                    .ok()
            })
            .map(|head| head.height);
        if let Some(rows) = rows.filter(|rows| *rows > 0) {
            self.chosen
                .rows
                .insert(frame, (row + 1) % rows);
        }
    }

    /// Returns a question for each picture that the gallery of an open card shows, and that is
    /// not held of the newest collect in the view it shows and as large as its card has room for
    /// it, unless a picture of that frame is on its way: so a row, a view or a card that changes
    /// meanwhile is asked once that picture came.
    pub(super) fn pictures(&mut self) -> Vec<Ask> {
        let told = &mut self.told;
        let Some(newest) = told
            .collected
            .as_ref()
            .map(|collected| collected.revision)
        else {
            return Vec::new();
        };
        let shown = self
            .shown
            .cards
            .values()
            .filter_map(|card| {
                let room = room(card.bounds.size());
                Some((
                    card.gallery
                        .as_ref()?,
                    room,
                ))
            })
            .filter(|(gallery, _)| gallery.rows > Some(0));
        let mut asks = Vec::new();
        for (gallery, room) in shown {
            let key = (
                gallery
                    .frame
                    .clone(),
                gallery.row,
            );
            let view = self
                .chosen
                .views
                .get(&gallery.frame)
                .copied();
            // text drawn for less room than it reads in is shown smaller, not drawn smaller
            let size = [
                room.width
                    .max(FIGURE.width),
                room.height
                    .max(FIGURE.height),
            ];
            let size = Some(size.map(|side| side.round() as u32));
            let is_held = told
                .pictures
                .get(&key)
                .is_some_and(|drawn| {
                    (drawn.revision, drawn.view, drawn.size) == (newest, view, size)
                });
            if !is_held
                && told
                    .drawing
                    .insert(key.0)
            {
                asks.push(Ask::Picture {
                    frame: gallery
                        .frame
                        .clone(),
                    column: gallery
                        .column
                        .to_owned(),
                    row: gallery.row,
                    view,
                    size,
                });
            }
        }
        asks
    }
}
