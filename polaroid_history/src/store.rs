//! All that the file of a history holds, and what holds after every change of it.
//!
//! The list has the newest checkpoint first, so each comes before the one that it stands on. The
//! names lie on the checkpoints themselves, so none leads to what is gone, and after every change
//! a name leads to each checkpoint.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::file::Archive;

/// The number of a checkpoint, its own for good: no other one is ever given it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Id(pub(crate) u64);

/// A checkpoint of a pipeline file, without the pipeline itself.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub id: Id,
    /// The checkpoint that it stands on; none for a first one.
    pub parent: Option<Id>,
    /// What a person said of it.
    pub message: String,
    /// What the clock read as it was set.
    pub time: String,
    /// The branches that end at it.
    pub branches: Vec<String>,
    pub labels: Vec<String>,
    /// The checksum of its pipeline, which tells that of another checkpoint apart.
    pub(crate) crc32: u32,
}

/// A place in a history, which another window may have changed since.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Place {
    /// The checkpoint that the next one stands on.
    pub here: Option<Id>,
    /// The branch that the next one moves, of those that end `here`.
    pub branch: Option<String>,
}

/// All that the file of a history holds.
#[derive(Default, Serialize, Deserialize)]
pub struct Store {
    /// Where the next window that opens the pipeline file stands.
    pub place: Place,
    /// The checkpoints, the newest first.
    pub list: Vec<Checkpoint>,
    /// What each checkpoint that was deleted stood on.
    pub gone: BTreeMap<Id, Option<Id>>,
    /// The archive that this was read from, which has the pipelines.
    #[serde(skip)]
    pub before: Option<Archive>,
    /// The checkpoint that is new, and its pipeline as Save writes it.
    #[serde(skip)]
    pub added: Option<(Id, Vec<u8>)>,
}

/// One of the two lists of names of a checkpoint.
pub type Names = fn(&mut Checkpoint) -> &mut Vec<String>;

pub const BRANCHES: Names = |checkpoint| &mut checkpoint.branches;

pub const LABELS: Names = |checkpoint| &mut checkpoint.labels;

impl Place {
    /// Returns the branch in `list` that a checkpoint set here moves: the one meant, or the newest.
    pub fn moves<'a>(
        &self,
        list: &'a [Checkpoint],
    ) -> Option<&'a String> {
        let here = list
            .iter()
            .find(|checkpoint| Some(checkpoint.id) == self.here)?;
        let mut ends = here.branches.iter();
        ends.find(|name| Some(*name) == self.branch.as_ref())
            .or(here.branches.last())
    }
}

impl Store {
    /// Returns the checkpoint `id`, or says that it is gone.
    pub fn find(
        &mut self,
        id: Id,
    ) -> Result<&mut Checkpoint, String> {
        let mut list = self.list.iter_mut();
        let found = list.find(|checkpoint| checkpoint.id == id);
        found.ok_or_else(|| "this checkpoint is not in the history any more".to_owned())
    }

    /// Returns the checkpoint `at`, or where it was deleted the nearest one under it that is left.
    pub fn nearest(
        &self,
        mut at: Option<Id>,
    ) -> Option<Id> {
        // each stood on an older one, so one look from the newest down finds it
        for (gone, under) in self
            .gone
            .iter()
            .rev()
        {
            if at == Some(*gone) {
                at = *under;
            }
        }
        at.filter(|at| {
            self.list
                .iter()
                .any(|checkpoint| checkpoint.id == *at)
        })
    }

    /// Returns the number of the next checkpoint, which none has and none that was deleted had.
    pub fn free(&self) -> Option<Id> {
        let list = self
            .list
            .iter()
            .map(|checkpoint| checkpoint.id);
        let gone = self
            .gone
            .keys()
            .copied();
        let Id(last) = list
            .chain(gone)
            .max()
            .unwrap_or(Id(0));
        last.checked_add(1)
            .map(Id)
    }

    /// Puts `name` on the checkpoint `at`, trimmed, unless it is empty or taken, and returns it.
    pub fn name(
        &mut self,
        names: Names,
        name: &str,
        at: Id,
    ) -> Result<String, String> {
        let name = name
            .trim()
            .to_owned();
        if name.is_empty() {
            return Err("a name is needed".to_owned());
        }
        let mut list = self.list.iter_mut();
        if list.any(|checkpoint| names(checkpoint).contains(&name)) {
            return Err(format!("the name `{name}` is taken"));
        }
        names(self.find(at)?).push(name.clone());
        Ok(name)
    }

    /// Takes `name` off the checkpoint that has it, and returns which one that was.
    pub fn unname(
        &mut self,
        names: Names,
        name: &str,
    ) -> Result<Id, String> {
        for checkpoint in &mut self.list {
            let mut known = names(checkpoint).iter();
            if let Some(at) = known.position(|known| known == name) {
                names(checkpoint).remove(at);
                return Ok(checkpoint.id);
            }
        }
        Err(format!("there is no `{name}` in the history"))
    }

    /// Has a name lead to each checkpoint: one without begins a branch if it `is_spared`, or goes.
    pub fn settle(
        &mut self,
        is_spared: impl Fn(Id) -> bool,
    ) {
        let taken = self
            .list
            .iter()
            .flat_map(|checkpoint| {
                checkpoint
                    .branches
                    .clone()
            });
        let taken = BTreeSet::from_iter(taken);
        let mut free = (1_u64..)
            .map(|n| format!("branch-{n}"))
            .filter(|name| !taken.contains(name));
        let mut led_to = BTreeSet::new();
        self.list
            .retain_mut(|checkpoint| {
                let (branches, labels) = (&mut checkpoint.branches, &checkpoint.labels);
                if branches.is_empty() && labels.is_empty() && !led_to.contains(&checkpoint.id) {
                    if !is_spared(checkpoint.id) {
                        self.gone
                            .insert(checkpoint.id, checkpoint.parent);
                        return false;
                    }
                    branches.extend(free.next());
                }
                led_to.extend(checkpoint.parent);
                true
            });
    }
}
