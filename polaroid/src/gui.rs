//! The command `gui`: the editor's window on a pipeline file.

use std::path::PathBuf;

use polaroid_trust::User;

use crate::opened::loaded;
use crate::print::{self, Status};

/// Opens the window on the pipeline file `file`, and returns once it is closed.
pub fn gui(
    file: PathBuf,
    allow: Vec<String>,
    user: Result<User, String>,
) -> Status {
    let document = match loaded(&file) {
        Ok(document) => document,
        Err(status) => return status,
    };
    match polaroid_gui::run(document, file, allow, user) {
        Ok(()) => Status::Done,
        Err(why) => {
            print::err(&why);
            Status::Failed
        }
    }
}
