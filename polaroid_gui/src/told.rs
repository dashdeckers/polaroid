//! What the workers told: all the editor knows of the file beyond the file itself.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;
use polaroid_builtins::Methods;
use polaroid_core::{Fault, FrameId};
use polaroid_edit::Around;
use polaroid_work::{Answer, Check, Extent, Head, Hover, Known, Rows};

use crate::Picture;
use crate::sheet::Sheets;

/// How many rows of a frame are asked for at once.
pub const PAGE: usize = 200;

/// How many pictures the window holds: the newest.
pub const PICTURES: usize = 16;

/// What the workers told so far; each answer replaces what was held of its kind.
#[derive(Default)]
pub struct Told {
    pub known: Option<Known>,
    /// The methods of an expression: Polars' own, and the kernels of the plugins that loaded.
    pub methods: Methods,
    pub check: Option<Check>,
    pub collected: Option<Collected>,
    /// The rows held of each frame of the newest collect: the page that was asked last.
    pub rows: HashMap<FrameId, Rows>,
    /// The newest pictures held, each by its frame and its row.
    pub pictures: IndexMap<(FrameId, usize), Drawn>,
    /// The pictures asked of the newest collect that did not come yet.
    pub drawing: HashSet<(FrameId, usize)>,
    /// The sheets of the notes shown, which no worker but a thread of the program sets.
    pub sheets: Sheets,
}

/// A picture as it came: the collect it is of, and the picture with the bytes it was read
/// from, which are those a Run writes; or why its row cannot be drawn.
pub struct Drawn {
    pub revision: u64,
    /// The part of the figure it is of; none is the whole.
    pub view: Option<Extent>,
    /// Where its panels and its points are and what each point says, if its block tells.
    pub hover: Option<Hover>,
    pub picture: Result<(Picture, Vec<u8>), String>,
}

/// The newest collect: the file it is of, what each frame gave, and whether its writers wrote.
pub struct Collected {
    pub revision: u64,
    pub frames: HashMap<FrameId, Result<Head, Fault>>,
    pub written: Result<(), Fault>,
    /// The bytes the runner holds in kept frames.
    pub size: u64,
}

impl Told {
    /// Takes `answer` in, in place of what was held of its kind.
    pub fn take(
        &mut self,
        answer: Answer,
    ) {
        match answer {
            Answer::Known(known) => {
                let sound = known
                    .kernels
                    .iter()
                    .filter_map(|(name, schema)| {
                        let schema = schema
                            .as_ref()
                            .ok()?;
                        Some((name.as_str(), schema))
                    });
                self.methods = Methods::with(sound);
                self.known = Some(known);
            }
            Answer::Checked(check) => self.check = Some(check),
            Answer::Collected {
                revision,
                frames,
                written,
                size,
                ..
            } => {
                let frames: HashMap<_, _> = frames
                    .into_iter()
                    .collect();
                // the rows held of a frame stay until its new page came, so that no table is
                // empty in between, and the pictures are asked anew
                self.rows
                    .retain(|frame, _| frames.contains_key(frame));
                self.drawing.clear();
                self.collected = Some(Collected {
                    revision,
                    frames,
                    written,
                    size,
                });
            }
            // rows of a collect that another has replaced are of no frame shown
            Answer::Rows(rows) if self.is_newest(rows.revision) => {
                self.rows
                    .insert(rows.frame.clone(), rows);
            }
            Answer::Picture(drawn) if self.is_newest(drawn.revision) => {
                let key = (drawn.frame, drawn.row);
                self.drawing
                    .remove(&key);
                let picture = drawn
                    .bytes
                    .and_then(|bytes| Ok((Picture::of(&bytes)?, bytes)));
                let drawn = Drawn {
                    revision: drawn.revision,
                    view: drawn.view,
                    hover: drawn.hover,
                    picture,
                };
                // the newest is the last, and the oldest goes once there are too many
                self.pictures
                    .shift_remove(&key);
                self.pictures
                    .insert(key, drawn);
                if self.pictures.len() > PICTURES {
                    self.pictures
                        .shift_remove_index(0);
                }
            }
            _ => {}
        }
    }

    /// Forgets the newest collect, its rows and its pictures, as a runner that is ended does.
    pub fn forget(&mut self) {
        self.collected = None;
        self.rows.clear();
        self.pictures
            .clear();
        self.drawing.clear();
    }

    /// Returns the bytes the runner holds in kept frames.
    pub fn held(&self) -> u64 {
        self.collected
            .as_ref()
            .map_or(0, |collected| collected.size)
    }

    /// Checks whether the newest collect is the one at `revision`.
    fn is_newest(
        &self,
        revision: u64,
    ) -> bool {
        self.collected
            .as_ref()
            .is_some_and(|collected| collected.revision == revision)
    }

    /// Returns what surrounds the file, by which an edit is judged; nothing until a worker told.
    pub fn around(&self) -> Around {
        let Some(known) = &self.known else {
            return Around::default();
        };
        Around {
            blocks: known
                .blocks
                .keys()
                .cloned()
                .collect(),
            groups: known
                .groups
                .iter()
                .map(|(name, group)| (name.as_str().into(), group.clone()))
                .collect::<IndexMap<_, _>>(),
        }
    }
}
