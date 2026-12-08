//! What the workers told: all the editor knows of the file beyond the file itself.

use std::collections::HashMap;

use indexmap::IndexMap;
use polaroid_builtins::Methods;
use polaroid_core::{Fault, FrameId};
use polaroid_edit::Around;
use polaroid_work::{Answer, Check, Head, Known, Rows};

/// How many rows of a frame are asked for at once.
pub const PAGE: usize = 200;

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
                // the rows held are of the collect before
                self.rows.clear();
                self.collected = Some(Collected {
                    revision,
                    frames: frames
                        .into_iter()
                        .collect(),
                    written,
                    size,
                });
            }
            // rows of a collect that another has replaced are of no frame shown
            Answer::Rows(rows) if self.is_of_newest(&rows) => {
                self.rows
                    .insert(rows.frame.clone(), rows);
            }
            _ => {}
        }
    }

    /// Forgets the newest collect and its rows, as a runner that is ended does.
    pub fn forget(&mut self) {
        self.collected = None;
        self.rows.clear();
    }

    /// Returns the bytes the runner holds in kept frames.
    pub fn held(&self) -> u64 {
        self.collected
            .as_ref()
            .map_or(0, |collected| collected.size)
    }

    /// Checks whether `rows` are of the newest collect.
    fn is_of_newest(
        &self,
        rows: &Rows,
    ) -> bool {
        self.collected
            .as_ref()
            .is_some_and(|collected| collected.revision == rows.revision)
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
