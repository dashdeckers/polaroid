//! The arguments of the command line, read by hand, and the usage text that explains them.

use std::ffi::OsString;
use std::path::PathBuf;

/// The usage, printed by `--help` on the standard output and after a mistake on the error output.
pub const USAGE: &str = "\
usage: polaroid <command> [flags]

  run <file>              runs every node that writes, into the file's output directory
      --locate            when Polars fails, finds the node that failed: each node above the
                          targets is run alone, so it costs a run for each node
      --verbose           also writes the plans Polars runs into the log
  check <file>            checks the file and prints its faults and the columns of every frame
  hand-over <file>        hands the file's output directory over to polaroid, whatever is in it;
                          a run replaces only its own targets there

  --help                  prints this
  --version               prints the version of Polars that pipeline files are for

exit status: 0 done, 1 the file has faults, 2 polaroid was used wrongly, 3 the command failed";

/// A command the arguments ask for.
pub enum Command {
    Run {
        file: PathBuf,
        locate: bool,
        verbose: bool,
    },
    Check {
        file: PathBuf,
    },
    HandOver {
        file: PathBuf,
    },
    Help,
    Version,
}

/// Returns the command `arguments` ask for, or what is wrong with them.
pub fn parse(arguments: &[OsString]) -> Result<Command, String> {
    let Some((first, rest)) = arguments.split_first() else {
        return Err("no command is given".to_owned());
    };
    match first.to_str() {
        _ if arguments.contains(&"--help".into()) => Ok(Command::Help),
        Some("--version") => Ok(Command::Version),
        Some("run") => {
            let (files, flags) = given("run", rest, &["--locate", "--verbose"])?;
            Ok(Command::Run {
                file: one("run", &files)?,
                locate: flags.contains(&"--locate"),
                verbose: flags.contains(&"--verbose"),
            })
        }
        Some("check") => Ok(Command::Check {
            file: one("check", &given("check", rest, &[])?.0)?,
        }),
        Some("hand-over") => Ok(Command::HandOver {
            file: one("hand-over", &given("hand-over", rest, &[])?.0)?,
        }),
        _ => Err(format!("`{}` is not a command", first.display())),
    }
}

/// Returns the words given to `command` in `rest` and which of its `flags`, or a flag it lacks.
fn given<'a>(
    command: &str,
    rest: &'a [OsString],
    flags: &[&'static str],
) -> Result<(Vec<&'a OsString>, Vec<&'static str>), String> {
    let mut words = Vec::new();
    let mut set = Vec::new();
    for argument in rest {
        match flags
            .iter()
            .find(|flag| argument == **flag)
        {
            Some(flag) => set.push(*flag),
            None if argument
                .as_encoded_bytes()
                .starts_with(b"-") =>
            {
                return Err(format!(
                    "`{}` is not a flag of `{command}`",
                    argument.display()
                ));
            }
            None => words.push(argument),
        }
    }
    Ok((words, set))
}

/// Returns the one pipeline file among the `words` that `command` is given, or what is wrong.
fn one(
    command: &str,
    words: &[&OsString],
) -> Result<PathBuf, String> {
    match words {
        [] => Err(format!("`{command}` takes a pipeline file")),
        [file] => Ok(PathBuf::from(file)),
        [_, more, ..] => Err(format!(
            "`{command}` takes one pipeline file, and `{}` is one more",
            more.display()
        )),
    }
}
