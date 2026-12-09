//! The gallery of an open card: the picture of one row of the frame it shows.

use polaroid_core::FrameId;

use super::{Given, Output};
use crate::{Picture, Told, catalog};

/// The gallery of a card: the frame and its column of pictures, and the one that is shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Gallery {
    pub frame: FrameId,
    pub column: &'static str,
    /// How many rows the frame has, a picture each; none until a kept frame ran.
    pub rows: Option<usize>,
    /// The row whose picture is shown, which is the window's to know.
    pub row: usize,
    /// The picture of that row, or why it cannot be drawn; none until it came.
    pub picture: Option<Result<Picture, String>>,
    /// Whether the picture is of an older file than the one shown.
    pub is_old: bool,
    /// Whether it goes through its rows by itself.
    pub is_playing: bool,
}

impl Gallery {
    /// Returns the gallery of `output` of a node of `block` as it is `given`; none for a block
    /// that draws no pictures.
    pub(super) fn new(
        block: &str,
        output: &Output,
        given: &Given,
    ) -> Option<Gallery> {
        let column = catalog::pictures(block)?;
        let frame = output
            .path
            .clone()?;
        let told = given.told;
        // as its table, it is of a kept frame alone
        let head = told
            .collected
            .as_ref()
            .filter(|_| output.is_kept)
            .and_then(|collected| {
                collected
                    .frames
                    .get(&frame)?
                    .as_ref()
                    .ok()
            });
        let rows = head.map(|head| head.height);
        let last = rows
            .unwrap_or_default()
            .saturating_sub(1);
        let row = given
            .chosen
            .rows
            .get(&frame)
            .map_or(0, |row| last.min(*row));
        let drawn = told
            .pictures
            .get(&(frame.clone(), row));
        Some(Gallery {
            picture: drawn.map(|drawn| {
                drawn
                    .picture
                    .clone()
                    .map(|(picture, _)| picture)
            }),
            is_old: drawn.is_some_and(|drawn| drawn.revision != given.revision),
            is_playing: given
                .chosen
                .playing
                .as_ref()
                == Some(&frame),
            frame,
            column,
            rows,
            row,
        })
    }
}

/// Returns the newest figure held of `output` by what was `told`, of whichever row.
pub(super) fn thumb(
    output: &Output,
    told: &Told,
) -> Option<Picture> {
    let held = told
        .pictures
        .iter()
        .rev()
        .filter(|((frame, _), _)| Some(frame) == output.path.as_ref());
    let mut drawn = held.filter_map(|(_, drawn)| {
        drawn
            .picture
            .as_ref()
            .ok()
    });
    drawn
        .next()
        .map(|(picture, _)| picture.clone())
}
