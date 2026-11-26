//! `allow`: a plugin beside a pipeline file remembered, so that later commands load it.

use std::path::Path;

use polaroid_library::{beside, find, trusted};
use polaroid_trust::User;

use crate::opened::{directory, loaded};
use crate::plugins::said;
use crate::print::{self, Status};

/// Remembers the library of the plugin `plugin` beside `file`, without loading it.
pub fn allow(
    file: &Path,
    plugin: &str,
    user: &User,
) -> Status {
    if let Err(status) = loaded(file) {
        return status;
    }
    let found = find(&user.plugins(Some(directory(file))));
    if let Some(plugins) = found
        .plugins
        .iter()
        .find(|own| own.name() == plugin && trusted(user, own.directory()))
        .and_then(|own| {
            own.directory()
                .parent()
        })
    {
        print::err(&format!(
            "`{plugin}` loads by itself from `{}`",
            plugins.display()
        ));
        return Status::Done;
    }
    let library = match beside(user, &found, plugin, file) {
        Ok(library) => library,
        Err(unallowable) => return said(unallowable),
    };
    match user.allow(library) {
        Ok(real) => {
            print::err(&format!(
                "the library `{}` is allowed for every pipeline file that reaches it, until it \
                 changes",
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
