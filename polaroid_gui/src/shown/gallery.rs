//! The gallery of an open card: the picture of one row of the frame it shows.

use iced::Point;
use polaroid_core::FrameId;
use polaroid_work::Hover;

use super::{Given, Output};
use crate::{Picture, Told, catalog};

/// How near a point the cursor is to be for the point to be said, in widths of the picture.
const NEAR: f32 = 0.03;

/// The cursor over the figure of the gallery of a frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Pointed {
    pub frame: FrameId,
    /// Where it is along the width and down the height of the picture, each from 0 to 1.
    pub at: Point,
    /// Whether it holds the figure to move it: along its horizontal axes, and its vertical.
    pub held: [bool; 2],
}

/// The gallery of a card: the frame and its column of pictures, and the one that is shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Gallery {
    pub frame: FrameId,
    pub column: &'static str,
    /// How many rows the frame has, a picture each; or why there are none to count.
    pub rows: Result<usize, String>,
    /// The row whose picture is shown, which is the window's to know.
    pub row: usize,
    /// The picture of that row, or why it cannot be drawn; none until it came.
    pub picture: Option<Result<Picture, String>>,
    /// Whether what is shown is faded: a picture that is old, or that stands in for the one of
    /// the row, unless a newer comes by itself.
    pub is_faded: bool,
    /// Whether the picture is of an older file than the one shown.
    pub is_old: bool,
    /// Whether it goes through its rows by itself.
    pub is_playing: bool,
    /// The point of the figure under the cursor: its place in the picture, each way from 0
    /// to 1, and what it says.
    pub said: Option<(Point, String)>,
    /// Whether a part of the figure is shown, not all of it.
    pub is_zoomed: bool,
    /// Whether the cursor holds the figure to move it.
    pub is_held: bool,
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
        let gave = told
            .collected
            .as_ref()
            .and_then(|collected| {
                collected
                    .frames
                    .get(&frame)
            });
        let stop = given
            .stopped
            .get(&frame.node);
        let rows = match (gave, stop) {
            _ if !output.is_kept => Err(
                "No figure yet: this plot is not kept. The small table beside its name keeps it."
                    .into(),
            ),
            (Some(Ok(head)), _) => Ok(head.height),
            // what failed in an older file says nothing of the file shown
            (Some(Err(_)), _)
                if told
                    .of(given.revision)
                    .is_some() =>
            {
                Err("No figure: its rows could not be made, and the card says why above.".into())
            }
            (_, Some(stop)) => Err(format!(
                "No figure: a Run leaves this plot out, as `{stop}` is stopped."
            )),
            (_, None) => Err("No figure yet: a Run gives the rows it is drawn of.".into()),
        };
        let last = rows
            .as_ref()
            .map_or(0, |rows| rows.saturating_sub(1));
        let row = given
            .chosen
            .rows
            .get(&frame)
            .map_or(0, |row| last.min(*row));
        let drawn = told.drawn(&frame, row);
        let pointed = given
            .chosen
            .pointed
            .as_ref()
            .filter(|pointed| pointed.frame == frame);
        let said = pointed.and_then(|pointed| {
            let drawn = drawn?;
            let (picture, _) = drawn
                .picture
                .as_ref()
                .ok()?;
            said(
                drawn
                    .hover
                    .as_ref()?,
                pointed.at,
                picture.tall(),
            )
        });
        let is_old = drawn.is_some_and(|drawn| drawn.revision != given.revision);
        Some(Gallery {
            said,
            is_zoomed: given
                .chosen
                .views
                .contains_key(&frame),
            is_held: pointed.is_some_and(|pointed| pointed.held != [false; 2]),
            picture: drawn.map(|drawn| {
                drawn
                    .picture
                    .clone()
                    .map(|(picture, _)| picture)
            }),
            is_faded: (is_old || drawn.is_none()) && (!given.chosen.is_live || stop.is_some()),
            is_old,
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

/// Returns the point of `hover` nearest `at` in a picture that is `tall` for its width, with
/// what it says; none where no point is near.
fn said(
    hover: &Hover,
    at: Point,
    tall: f32,
) -> Option<(Point, String)> {
    let off = |(x, y, _): &(f32, f32, String)| (x - at.x).hypot((y - at.y) * tall);
    hover
        .points
        .iter()
        .min_by(|a, b| off(a).total_cmp(&off(b)))
        .filter(|point| off(point) <= NEAR)
        .map(|(x, y, words)| (Point::new(*x, *y), words.clone()))
}

/// Returns the newest figure held of `output` by what was `told`, of whichever row.
pub(super) fn thumb(
    output: &Output,
    told: &Told,
) -> Option<Picture> {
    let frame = output
        .path
        .as_ref()?;
    let held = told
        .pictures
        .get(frame)?;
    held.values()
        .rev()
        .find_map(|drawn| {
            let (picture, _) = drawn
                .picture
                .as_ref()
                .ok()?;
            Some(picture.clone())
        })
}
