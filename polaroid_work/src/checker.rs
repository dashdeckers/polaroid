//! What a checker answers: a file's surroundings opened, and a document checked from there.

use std::fs;
use std::path::{Path, PathBuf};

use polaroid_core::names::Names;
use polaroid_core::{Document, Kernels, Pipeline, Registry, check};
use polaroid_library::{Load, Plugins, Refused, directory, plugins, trusted};
use polaroid_trust::User;

use crate::answer::Answer;
use crate::check::Check;
use crate::collector::Collected;
use crate::known::{Known, Library, Standing};
use crate::worker::Worker;

impl Worker {
    /// Opens the surroundings of `file`: decides its plugins as the command line does.
    pub(crate) fn open(
        &mut self,
        file: Option<PathBuf>,
        allow: &[String],
    ) -> Answer {
        let mut registry = Registry::new(self.blocks.clone());
        let (libraries, unused, kernels) = match &self.user {
            Ok(user) => match plugins(user, file.as_deref(), allow, &mut registry) {
                Ok(found) => (libraries(&found, user), unused(&found), found.kernels),
                Err(unallowable) => return Answer::Refused(unallowable.to_string()),
            },
            Err(why) => (Vec::new(), vec![why.clone()], Kernels::default()),
        };
        let known = Known::new(&registry, &kernels, libraries, unused);
        // rows collected with other blocks and kernels are of no use to these
        if self.known.as_ref() != Some(&known) {
            self.session.clear();
            self.collected = Collected::default();
            self.reader.clear();
        }
        self.registry = registry;
        self.kernels = kernels;
        self.file = file;
        self.known = Some(known.clone());
        Answer::Known(known)
    }

    /// Checks `document` from the directory of the file opened, with its blocks and kernels.
    pub(crate) fn pipeline(
        &self,
        document: &Document,
    ) -> Pipeline {
        let beside = self
            .file
            .as_deref()
            .map(directory);
        check(document, &self.registry, &self.kernels, beside)
    }

    /// Checks `document` and returns what was found as data.
    pub(crate) fn check(
        &self,
        revision: u64,
        document: &Document,
    ) -> Check {
        let names = Names {
            document,
            kernels: &self.kernels,
        };
        Check::of(&self.pipeline(document), &self.registry, names, revision)
    }
}

/// Returns how each plugin found stands: loaded, waiting for a person, or refused and why.
fn libraries(
    found: &Plugins,
    user: &User,
) -> Vec<Library> {
    found
        .plugins
        .iter()
        .map(|(plugin, load)| Library {
            name: plugin
                .name()
                .to_owned(),
            standing: match load {
                Load::Loaded(_) => Standing::Loaded,
                Load::Waits(_) => Standing::Waiting,
                Load::Refused(refused) => Standing::Refused(
                    refused
                        .reason
                        .clone(),
                ),
            },
            asked: plugin
                .library()
                .filter(|_| !trusted(user, plugin.directory()))
                .map(Path::to_path_buf),
            built: plugin
                .library()
                .and_then(|library| {
                    let file = fs::metadata(library).ok()?;
                    let written = file
                        .modified()
                        .ok()?;
                    Some((file.len(), written))
                }),
        })
        .collect()
}

/// Returns a line for each thing found that is no plugin, after why none beside a file is allowed.
fn unused(found: &Plugins) -> Vec<String> {
    let refused = found
        .refused
        .iter()
        .map(Refused::to_string);
    found
        .unread
        .clone()
        .into_iter()
        .chain(refused)
        .collect()
}
