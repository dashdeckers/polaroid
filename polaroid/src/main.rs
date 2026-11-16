//! The command line of polaroid: one binary that checks and runs pipeline files.

mod allow;
mod args;
mod beside;
mod check;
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

use crate::args::{Command, USAGE};
use crate::print::Status;

/// Reads the environment and makes the registry once, and does what the arguments ask with them.
fn main() -> ExitCode {
    let registry = Registry::new(polaroid_builtins::blocks());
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
    let status = match args::parse(
        arguments
            .get(1..)
            .unwrap_or_default(),
    ) {
        Ok(Command::Run {
            file,
            locate,
            verbose,
            allow,
        }) => run::run(
            &file,
            (locate, verbose),
            &allow,
            &registry,
            &user,
            &arguments,
        ),
        Ok(Command::Check { file, allow }) => check::check(&file, &allow, &registry, &user),
        Ok(Command::HandOver { file }) => hand_over::hand_over(&file, &registry),
        Ok(Command::Plugins { file }) => plugins::plugins(file.as_deref(), &user),
        Ok(Command::Allow { file, plugin }) => allow::allow(&file, &plugin, &user),
        Ok(Command::Help) => print::out(USAGE),
        Ok(Command::Version) => print::out(&format!("polaroid for Polars {}", polars::VERSION)),
        Err(wrong) => {
            print::err(&wrong);
            print::err(USAGE);
            Status::Wrong
        }
    };
    status.into()
}
