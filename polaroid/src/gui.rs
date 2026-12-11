//! The command `gui`: the editor's window on a pipeline file.

use std::path::PathBuf;

use polaroid_gui::File;
use polaroid_trust::User;

use crate::opened::loaded;
use crate::print::{self, Status};

/// Opens the window on the pipeline file `file`, and returns once it is closed. With no file, or
/// one that is not there yet, the window opens on a new file, which its first Save writes.
pub fn gui(
    file: Option<PathBuf>,
    allow: Vec<String>,
    user: Result<User, String>,
) -> Status {
    let there = file
        .as_deref()
        .filter(|file| file.exists());
    let document = match there.map(loaded) {
        Some(Ok(document)) => document,
        Some(Err(status)) => return status,
        None => File::empty(),
    };
    match polaroid_gui::run(document, file, allow, user) {
        Ok(()) => Status::Done,
        Err(why) => {
            print::err(&why);
            Status::Failed
        }
    }
}

/// Starts the window in a process of its own and leaves at once: a double click on Windows gives
/// the program a console, which would else stay open behind the window.
#[cfg(windows)]
pub fn apart() -> Status {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    // CREATE_NO_WINDOW: the console of the new process, which its workers share, is never shown
    let started = std::env::current_exe().and_then(|program| {
        Command::new(program)
            .arg("gui")
            .creation_flags(0x0800_0000)
            .spawn()
    });
    match started {
        Ok(_) => Status::Done,
        Err(why) => {
            print::err(&format!("the window could not be started: {why}"));
            Status::Failed
        }
    }
}
