//! The command line of polaroid: one binary that checks and runs pipeline files.

mod allow;
mod args;
mod check;
mod gui;
mod hand_over;
mod log;
mod opened;
mod plugins;
mod print;
mod run;

use std::env;
use std::path::Path;
use std::process::ExitCode;

use polaroid_core::Registry;
use polaroid_trust::User;
use polaroid_work::{Worker, as_child};

use crate::args::{Command, USAGE};
use crate::print::Status;

/// Reads the environment and makes the registry once, and does what the arguments ask with them.
fn main() -> ExitCode {
    let blocks: Vec<_> = polaroid_builtins::blocks()
        .into_iter()
        .chain(polaroid_plot::blocks())
        .collect();
    let arguments: Vec<_> = env::args_os().collect();
    let program = env::current_exe()
        .ok()
        .and_then(|program| {
            program
                .parent()
                .map(Path::to_path_buf)
        });
    let user = User::new(
        env::var_os("POLAROID_USER_DIRECTORY"),
        env::home_dir(),
        program,
    );
    // started as the worker of a window, the program serves its blocks and takes no command
    if let Some(served) = as_child(|| Worker::new(blocks.clone(), user.clone())) {
        let status = served.map_or_else(
            |why| {
                print::err(&why);
                Status::Failed
            },
            |()| Status::Done,
        );
        return status.into();
    }
    #[cfg(windows)]
    if arguments.len() < 2 {
        return gui::apart().into();
    }
    let mut registry = Registry::new(blocks);
    let status = match (
        args::parse(
            arguments
                .get(1..)
                .unwrap_or_default(),
        ),
        &user,
    ) {
        (Err(wrong), _) => {
            print::err(&wrong);
            print::err(USAGE);
            Status::Wrong
        }
        (Ok(Command::Help), _) => print::out(USAGE),
        (Ok(Command::Version), _) => print::out(&print::version()),
        (Ok(Command::HandOver { file }), _) => hand_over::hand_over(&file, &registry),
        // the window opens with no user directory too: its sidebar says why it has no plugin
        (Ok(Command::Gui { file, allow }), user) => gui::gui(file, allow, user.clone()),
        (Ok(_), Err(why)) => {
            print::err(why);
            Status::Failed
        }
        (
            Ok(Command::Run {
                file,
                locate,
                verbose,
                allow,
            }),
            Ok(user),
        ) => run::run(
            &file,
            locate,
            verbose,
            &allow,
            &mut registry,
            user,
            &arguments,
        ),
        (Ok(Command::Check { file, allow }), Ok(user)) => {
            check::check(&file, &allow, &mut registry, user)
        }
        (Ok(Command::Plugins { file }), Ok(user)) => {
            plugins::plugins(file.as_deref(), &mut registry, user)
        }
        (Ok(Command::Allow { file, plugin }), Ok(user)) => allow::allow(&file, &plugin, user),
    };
    status.into()
}
