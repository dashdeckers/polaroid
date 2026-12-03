//! What a checker answers: a file's surroundings opened, and a document checked from there.

use std::path::Path;

use polaroid_core::names::Names;
use polaroid_core::{Document, Kernels, NodeId, Pipeline, Registry, check};
use polaroid_library::{Plugins, Refused, directory, plugins};

use crate::answer::Answer;
use crate::check::Check;
use crate::known::{Known, Library, Standing};
use crate::worker::Worker;

impl Worker {
    /// Opens the surroundings of `file`: decides its plugins as the command line does.
    pub(crate) fn open(
        &mut self,
        file: Option<&Path>,
        allow: &[String],
    ) -> Answer {
        let mut registry = Registry::new(self.blocks.clone());
        let (libraries, unused, kernels) = match &self.user {
            Ok(user) => match plugins(user, file, allow, &mut registry) {
                Ok(found) => (libraries(&found), unused(&found), found.kernels),
                Err(unallowable) => return Answer::Refused(unallowable.to_string()),
            },
            Err(why) => (Vec::new(), vec![why.clone()], Kernels::default()),
        };
        let known = Known::new(&registry, &kernels, libraries, unused);
        self.registry = registry;
        self.kernels = kernels;
        self.directory = file
            .map(directory)
            .unwrap_or(Path::new(""))
            .to_path_buf();
        Answer::Known(known)
    }

    /// Checks `document` from the directory of the file opened, with its blocks and kernels.
    pub(crate) fn pipeline(
        &self,
        document: &Document,
    ) -> Pipeline {
        check(document, &self.registry, &self.kernels, &self.directory)
    }

    /// Checks `document` and returns what was found as data, in detail for the nodes `shown`.
    pub(crate) fn check(
        &self,
        revision: u64,
        document: &Document,
        shown: &[NodeId],
    ) -> Check {
        let names = Names {
            document,
            kernels: &self.kernels,
        };
        Check::of(
            &self.pipeline(document),
            &self.registry,
            names,
            revision,
            shown,
        )
    }
}

/// Returns how each plugin found stands: loaded, waiting for a person, or refused and why.
fn libraries(found: &Plugins) -> Vec<Library> {
    let standing = |(waits, load): (&bool, &Result<_, Refused>)| match (waits, load) {
        (true, _) => Standing::Waiting,
        (false, Ok(_)) => Standing::Loaded,
        (false, Err(refused)) => Standing::Refused(
            refused
                .reason
                .clone(),
        ),
    };
    let standings = found
        .waits
        .iter()
        .zip(&found.loads)
        .map(standing);
    found
        .found
        .plugins
        .iter()
        .zip(standings)
        .map(|(plugin, standing)| Library {
            name: plugin
                .name()
                .to_owned(),
            standing,
        })
        .collect()
}

/// Returns a line for each thing found that is no plugin, after why none beside a file is allowed.
fn unused(found: &Plugins) -> Vec<String> {
    let refused = found
        .found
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
