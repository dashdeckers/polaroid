//! The end of a swap run: every old target moved aside, every new one in, or all put back.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;

use polaroid_core::{Fault, Stage};

use super::{Door, Mode, NEW, OLD, joined};
use crate::way::{remove, way};

/// A move the swap made: the target's place in the list, from where, and to where.
type Move = (usize, PathBuf, PathBuf);

impl Door {
    /// Moves every target in, in swap mode, and deletes the old ones, or puts back what it moved.
    pub(crate) fn finish(self) -> Result<(), Fault> {
        if self.mode == Mode::Direct {
            return Ok(());
        }
        let (mut moves, mut made) = (Vec::new(), Vec::new());
        if let Err(fault) = self.swap(&mut moves, &mut made) {
            return Err(self.undo(fault, &moves, &made));
        }
        match way(&self.directory, &OLD, None).and_then(|old| remove(&old)) {
            Err(e) if e.kind() != ErrorKind::NotFound => {
                let why = format!(
                    "every new target is in place, but `.polaroid_run/old` could not be deleted \
                     and still has the old ones: {e}"
                );
                Err(Fault::new(Stage::Output, why))
            }
            _ => Ok(()),
        }
    }

    /// Moves old targets aside, then new ones to their places, noting each move and directory.
    fn swap(
        &self,
        moves: &mut Vec<Move>,
        made: &mut Vec<PathBuf>,
    ) -> Result<(), Fault> {
        for (at, target) in self
            .targets
            .iter()
            .enumerate()
        {
            let aside = self
                .aside(&target.names, made)
                .map_err(|e| target.cannot(e))?;
            moves.extend(aside.map(|(place, old)| (at, place, old)));
        }
        for (at, target) in self
            .targets
            .iter()
            .enumerate()
        {
            let (new, place) = self
                .moved_in(&target.names, made)
                .map_err(|e| target.cannot(e))?;
            moves.push((at, new, place));
        }
        Ok(())
    }

    /// Moves the new target at `names` from `new` to its place, and returns the move made.
    fn moved_in(
        &self,
        names: &[String],
        made: &mut Vec<PathBuf>,
    ) -> io::Result<(PathBuf, PathBuf)> {
        let new = way(&self.directory, &joined(&NEW, names), None)?;
        let place = way(&self.directory, names, Some(made))?;
        fs::rename(&new, &place)?;
        Ok((new, place))
    }

    /// Moves the old target at `names` into `old`, a link as a link, and returns the move made.
    fn aside(
        &self,
        names: &[String],
        made: &mut Vec<PathBuf>,
    ) -> io::Result<Option<(PathBuf, PathBuf)>> {
        let place = way(&self.directory, names, None)?;
        match fs::symlink_metadata(&place) {
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
            Ok(_) => {
                let old = way(&self.directory, &joined(&OLD, names), Some(made))?;
                fs::rename(&place, &old)?;
                Ok(Some((place, old)))
            }
        }
    }

    /// Undoes `moves` backwards and removes the directories made; adds to `fault` what stays moved.
    fn undo(
        &self,
        fault: Fault,
        moves: &[Move],
        made: &[PathBuf],
    ) -> Fault {
        let mut stuck: Vec<usize> = Vec::new();
        for (at, from, to) in moves.iter().rev() {
            if !stuck.contains(at) && fs::rename(to, from).is_err() {
                stuck.push(*at);
            }
        }
        for directory in made.iter().rev() {
            fs::remove_dir(directory).ok();
        }
        let kept: Vec<String> = stuck
            .iter()
            .rev()
            .filter_map(|at| {
                self.targets
                    .get(*at)
            })
            .map(|target| {
                format!(
                    "`{}`",
                    target
                        .written
                        .display()
                )
            })
            .collect();
        if kept.is_empty() {
            return fault;
        }
        let why = format!(
            "{}; then {} could not be put back and is left where it is, \
             with what `.polaroid_run/old` has",
            fault.why,
            kept.join(", ")
        );
        Fault { why, ..fault }
    }
}
