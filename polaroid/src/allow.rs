//! `allow`: a plugin beside a pipeline file remembered, so that later commands load it.

use std::path::Path;

use polaroid_core::Document;
use polaroid_library::find;
use polaroid_trust::User;

use crate::beside::{beside, directory, missing, trusted};
use crate::opened::user;
use crate::print::{self, Status};

/// Remembers the library of the plugin `plugin` beside `file`, without loading it.
pub fn allow(
    file: &Path,
    plugin: &str,
    found: &Result<User, String>,
) -> Status {
    let user = match user(found) {
        Ok(user) => user,
        Err(status) => return status,
    };
    if let Err(fault) = Document::load(file) {
        print::err(&fault.to_string());
        return Status::Faults;
    }
    let found = find(&user.plugins(Some(directory(file))));
    let shown = file.display();
    let Some(chosen) = found
        .plugins
        .iter()
        .find(|candidate| candidate.name() == plugin)
    else {
        print::err(&missing(plugin, &shown.to_string(), &beside(user, &found)));
        return Status::Wrong;
    };
    if trusted(user, chosen) {
        let place = match chosen
            .directory()
            .parent()
            == Some(
                &user
                    .directory()
                    .join("plugins"),
            ) {
            true => "in the user directory",
            false => "beside the program",
        };
        print::err(&format!("`{plugin}` is {place} and loads by itself"));
        return Status::Done;
    }
    if let Err(why) = user.allowed() {
        print::err(&format!("{why}; it is not written over: fix or delete it"));
        return Status::Failed;
    }
    match user.allow(chosen.library()) {
        Ok(()) => {
            let real = chosen
                .library()
                .canonicalize()
                .unwrap_or_else(|_| {
                    chosen
                        .library()
                        .to_path_buf()
                });
            print::err(&format!(
                "`{plugin}` beside `{shown}` is allowed until its library changes: `{}`",
                real.display()
            ));
            Status::Done
        }
        Err(why) => {
            print::err(&why);
            Status::Failed
        }
    }
}
