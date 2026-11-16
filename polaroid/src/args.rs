//! The arguments of the command line, read by hand, and the usage text that explains them.

use std::ffi::OsString;
use std::path::PathBuf;

/// The usage, printed by `--help` on the standard output and after a mistake on the error output.
pub const USAGE: &str = "\
usage: polaroid <command> [flags]

  check <file>            checks the file and prints its faults and the columns of every frame

  --help                  prints this
  --version               prints the version of Polars that pipeline files are for

exit status: 0 done, 1 the file has faults, 2 polaroid was used wrongly";

/// A command the arguments ask for.
pub enum Command {
    Check { file: PathBuf },
    Help,
    Version,
}

/// Returns the command `arguments` ask for, or what is wrong with them.
pub fn parse(arguments: &[OsString]) -> Result<Command, String> {
    match arguments {
        [] => Err("no command is given".to_owned()),
        [first, ..] if first == "--help" => Ok(Command::Help),
        [first, ..] if first == "--version" => Ok(Command::Version),
        [first, rest @ ..] if first == "check" => Ok(Command::Check {
            file: file("check", rest)?,
        }),
        [first, ..] => Err(format!("`{}` is not a command", first.display())),
    }
}

/// Returns the one pipeline file that `command` is given in `rest`, or what is wrong with `rest`.
fn file(
    command: &str,
    rest: &[OsString],
) -> Result<PathBuf, String> {
    let flag = rest
        .iter()
        .find(|argument| {
            argument
                .as_encoded_bytes()
                .starts_with(b"-")
        });
    match (flag, rest) {
        (Some(flag), _) => Err(format!("`{}` is not a flag of `{command}`", flag.display())),
        (None, []) => Err(format!("`{command}` takes a pipeline file")),
        (None, [file]) => Ok(PathBuf::from(file)),
        (None, [_, more, ..]) => Err(format!(
            "`{command}` takes one pipeline file, and `{}` is one more",
            more.display()
        )),
    }
}
