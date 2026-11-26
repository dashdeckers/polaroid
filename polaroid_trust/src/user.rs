//! The user directory, and the plugins directories in the order they are searched.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::allowed::{self, Allowed};

/// The user directory as an absolute path, and the directory of the program, if it is known.
#[derive(Clone, Debug)]
pub struct User {
    directory: PathBuf,
    program: Option<PathBuf>,
}

impl User {
    /// Returns the user directory: `variable` if given, else `.polaroid` in `home`; never relative.
    pub fn new(
        variable: Option<OsString>,
        home: Option<PathBuf>,
        program: Option<PathBuf>,
    ) -> Result<User, String> {
        let directory = variable
            .map(PathBuf::from)
            .or_else(|| home.map(|home| home.join(".polaroid")))
            .ok_or("there is no home directory: set POLAROID_USER_DIRECTORY")?;
        if !directory.is_absolute() {
            let why = "it is not an absolute path";
            return Err(format!(
                "`{}` cannot be the user directory: {why}",
                directory.display()
            ));
        }
        Ok(User { directory, program })
    }

    /// Returns the user directory.
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Returns the plugins directories: beside the pipeline file, the user's, then the program's.
    pub fn plugins(
        &self,
        pipeline_directory: Option<&Path>,
    ) -> Vec<PathBuf> {
        pipeline_directory
            .into_iter()
            .chain([self
                .directory
                .as_path()])
            .chain(
                self.program
                    .as_deref(),
            )
            .map(|directory| directory.join("plugins"))
            .collect()
    }

    /// Checks whether a plugin in `plugins` loads by itself: it is the user's or the program's.
    pub fn trusted(
        &self,
        plugins: &Path,
    ) -> bool {
        self.plugins(None)
            .iter()
            .any(|own| own == plugins)
    }

    /// Returns the libraries allowed, none if `allowed.json` is missing, or why it does not read.
    pub fn allowed(&self) -> Result<Allowed, String> {
        allowed::read(&self.directory)
    }

    /// Allows `library` by its real path and the hash of its bytes, and returns that real path.
    pub fn allow(
        &self,
        library: &Path,
    ) -> Result<PathBuf, String> {
        allowed::allow(&self.directory, library)
    }

    /// Forgets the permission of `library`, and returns its real path, none if it was not allowed.
    pub fn forget(
        &self,
        library: &Path,
    ) -> Result<Option<PathBuf>, String> {
        allowed::forget(&self.directory, library)
    }
}
