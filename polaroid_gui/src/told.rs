//! What the workers told: all the editor knows of the file beyond the file itself.

use std::collections::{HashMap, HashSet};

use iced::widget::image::Allocation;
use indexmap::IndexMap;
use polaroid_builtins::Methods;
use polaroid_core::{Fault, FrameId, NodeId};
use polaroid_edit::Around;
use polaroid_work::{self as work, Answer, Check, Extent, Head, Hover, Known, Rows};

use crate::Picture;
use crate::card::chain::Offers;
use crate::sheet::Sheets;
use crate::shown::settled;

/// How many rows of a frame are asked for at once.
pub const PAGE: usize = 200;

/// How many pictures the window holds of each frame: the newest.
pub const PICTURES: usize = 16;

/// What the workers told so far; each answer replaces what was held of its kind.
#[derive(Default)]
pub struct Told {
    pub known: Option<Known>,
    /// The methods of an expression: Polars' own, and the kernels of the plugins that loaded.
    pub methods: Methods,
    /// What the picks of a method offer of them.
    pub offers: Offers,
    pub check: Option<Check>,
    pub collected: Option<Collected>,
    /// The rows held of each frame that was collected: the page that was asked last.
    pub rows: HashMap<FrameId, Rows>,
    /// The newest pictures held of each frame, each by its row.
    pub pictures: HashMap<FrameId, IndexMap<usize, Drawn>>,
    /// The frames of which a picture was asked of the newest collect and did not come yet.
    pub drawing: HashSet<FrameId>,
    /// The sheets of the notes shown, which no worker but a thread of the program sets.
    pub sheets: Sheets,
}

/// A picture as it came: the collect it is of, and the picture with the bytes it was read
/// from; or why its row cannot be drawn.
pub struct Drawn {
    pub revision: u64,
    /// The part of the figure it is of; none is the whole.
    pub view: Option<Extent>,
    /// How wide and tall it was asked to be drawn; none is as its block says.
    pub size: Option<[u32; 2]>,
    /// Where its panels and its points are and what each point says, if its block tells.
    pub hover: Option<Hover>,
    pub picture: Result<(Picture, Vec<u8>), String>,
    /// What keeps its pixels loaded in the window; none where they are loaded as it is drawn.
    pub held: Option<Allocation>,
}

/// A picture of pixels, and what keeps them loaded in the window.
pub type Loaded = (Picture, Allocation);

/// What was collected of one state of the file: what each frame gave, and whether its writers
/// wrote.
pub struct Collected {
    pub revision: u64,
    pub frames: HashMap<FrameId, Result<Head, Fault>>,
    /// The writers of the newest Run that had any, which `written` is of.
    pub writers: Vec<NodeId>,
    pub written: Result<(), Fault>,
    /// The bytes the runner holds in kept frames.
    pub size: u64,
}

impl Told {
    /// Returns the picture held of row `row` of `frame`, if one is.
    pub fn drawn(
        &self,
        frame: &FrameId,
        row: usize,
    ) -> Option<&Drawn> {
        self.pictures
            .get(frame)?
            .get(&row)
    }

    /// Takes in the picture a worker `drew`, with what the window `loaded` of it where it
    /// did so before it tells: such a picture is drawn in the frame it is first shown in,
    /// and the one before it is shown until then.
    pub fn draw(
        &mut self,
        drew: work::Picture,
        loaded: Option<Loaded>,
    ) {
        // a picture of a collect that another has replaced is of no frame shown
        let Some(_) = self.of(drew.revision) else {
            return;
        };
        self.drawing
            .remove(&drew.frame);
        let (ready, held) = loaded.unzip();
        let picture = drew
            .bytes
            .and_then(|bytes| {
                let picture = ready.map_or_else(|| Picture::of(&bytes), Ok)?;
                Ok((picture, bytes))
            });
        let drawn = Drawn {
            revision: drew.revision,
            view: drew.view,
            size: drew.size,
            hover: drew.hover,
            picture,
            held,
        };
        // the newest is the last, and the oldest goes once there are too many
        let held = self
            .pictures
            .entry(drew.frame)
            .or_default();
        held.shift_remove(&drew.row);
        held.insert(drew.row, drawn);
        if held.len() > PICTURES {
            held.shift_remove_index(0);
        }
    }

    /// Takes `answer` in, in place of what was held of its kind.
    pub fn take(
        &mut self,
        answer: Answer,
    ) {
        match answer {
            Answer::Known(known) => {
                let known = laid(known);
                let sound = known
                    .kernels
                    .iter()
                    .filter_map(|(name, takes)| {
                        let takes = takes
                            .as_ref()
                            .ok()?;
                        Some((name.as_str(), takes))
                    });
                self.methods = Methods::with(sound);
                self.offers = Offers::of(&self.methods);
                self.known = Some(known);
            }
            Answer::Checked(check) => self.check = Some(check),
            Answer::Collected {
                revision,
                frames,
                writers,
                written,
                size,
                ..
            } => {
                let frames: HashMap<_, _> = frames
                    .into_iter()
                    .collect();
                self.drawing.clear();
                match &mut self.collected {
                    // a collect of the same file says nothing of the frames it was not asked
                    Some(held) if held.revision == revision => {
                        held.frames
                            .extend(frames);
                        held.size = size;
                        // Live asks no writer, and says nothing of those of a Run
                        if !writers.is_empty() {
                            (held.writers, held.written) = (writers, written);
                        }
                    }
                    held => {
                        // held rows stay until the new page comes: no table is empty in between
                        self.rows
                            .retain(|frame, _| frames.contains_key(frame));
                        *held = Some(Collected {
                            revision,
                            frames,
                            writers,
                            written,
                            size,
                        });
                    }
                }
            }
            // rows of a collect that another has replaced are of no frame shown
            Answer::Rows(rows)
                if self
                    .of(rows.revision)
                    .is_some() =>
            {
                self.rows
                    .insert(rows.frame.clone(), rows);
            }
            Answer::Picture(drawn) => self.draw(drawn, None),
            _ => {}
        }
    }

    /// Checks whether `known` is what is held already, with the places its groups were given.
    pub(crate) fn knows(
        &self,
        known: &Known,
    ) -> bool {
        let known = laid(known.clone());
        self.known() == Some(&known)
    }

    /// Forgets the newest collect, its rows and its pictures, as a runner that is ended does.
    pub fn forget(&mut self) {
        self.collected = None;
        self.rows.clear();
        self.pictures
            .clear();
        self.drawing.clear();
    }

    /// Returns what a worker knows of what surrounds the file; none until one told.
    pub fn known(&self) -> Option<&Known> {
        self.known.as_ref()
    }

    /// Returns the bytes the runner holds in kept frames.
    pub fn held(&self) -> u64 {
        self.collected
            .as_ref()
            .map_or(0, |collected| collected.size)
    }

    /// Returns what was collected of the file as it stood at `revision`, if anything was.
    pub fn of(
        &self,
        revision: u64,
    ) -> Option<&Collected> {
        self.collected
            .as_ref()
            .filter(|collected| collected.revision == revision)
    }

    /// Returns the paths of the nodes that ran for the file as it stood at `revision`: each that
    /// gave a frame or wrote, all that these read, and the cards of the groups they are in.
    pub(crate) fn ran(
        &self,
        revision: u64,
    ) -> HashSet<NodeId> {
        let Some(held) = self.of(revision) else {
            return HashSet::new();
        };
        // a frame of a group card is given by the node of its name inside
        let gave = held
            .frames
            .iter()
            .filter(|(_, gave)| gave.is_ok())
            .map(|(frame, _)| NodeId::from(&*frame.to_string()));
        let wrote = held
            .writers
            .iter()
            .filter(|_| held.written.is_ok())
            .cloned();
        let mut todo: Vec<NodeId> = gave
            .chain(wrote)
            .collect();
        let nodes = self
            .check
            .as_ref()
            .map(|check| &check.nodes);
        let mut ran = HashSet::new();
        while let Some(path) = todo.pop() {
            if ran.insert(path.clone()) {
                let found = nodes.and_then(|nodes| nodes.get(&path));
                let reads = found
                    .into_iter()
                    .flat_map(|found| &found.inputs)
                    .flatten();
                todo.extend(reads.map(|frame| frame.node.clone()));
                let card = path
                    .as_str()
                    .rsplit_once('/');
                todo.extend(card.map(|(card, _)| card.into()));
            }
        }
        ran
    }

    /// Returns what surrounds the file, by which an edit is judged; nothing until a worker told.
    pub fn around(&self) -> Around {
        let Some(known) = &self.known else {
            return Around::default();
        };
        Around {
            blocks: known
                .blocks
                .iter()
                .map(|(name, block)| (name.clone(), Vec::clone(&block.outputs)))
                .collect(),
            groups: known
                .groups
                .iter()
                .map(|(name, group)| (name.as_str().into(), group.clone()))
                .collect::<IndexMap<_, _>>(),
        }
    }
}

/// Returns `known` with a place for each node of the groups its plugins bring, which are shown and
/// ungrouped as those of the file.
fn laid(mut known: Known) -> Known {
    for (_, group) in &mut known.groups {
        settled(&mut group.nodes, &[]);
    }
    known
}
