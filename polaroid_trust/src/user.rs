//! The user directory, and the plugins directories in the order they are searched.

use std::path::{Path, PathBuf, absolute};

use crate::allowed::Allowed;

/// The user directory as an absolute path, and the directory of the program, if it is known.
#[derive(Clone, Debug)]
pub struct User {
    directory: PathBuf,
    program: Option<PathBuf>,
}

impl User {
    /// Returns the user directory: `variable` if given, else `.polaroid` in `home`, made absolute.
    pub fn new(
        variable: Option<PathBuf>,
        home: Option<PathBuf>,
        program: Option<PathBuf>,
    ) -> Result<User, String> {
        let directory = variable
            .or_else(|| home.map(|home| home.join(".polaroid")))
            .ok_or("there is no home directory: set POLAROID_USER_DIRECTORY")?;
        let directory = absolute(&directory).map_err(|e| {
            format!(
                "`{}` cannot be the user directory: {e}",
                directory.display()
            )
        })?;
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
        absolute(plugins).is_ok_and(|plugins| {
            self.plugins(None)
                .iter()
                .any(|own| absolute(own).is_ok_and(|own| own == plugins))
        })
    }

    /// Returns the libraries allowed, none if `allowed.json` is missing, or why it does not read.
    pub fn allowed(&self) -> Result<Allowed, String> {
        Allowed::read(&self.directory)
    }
}
