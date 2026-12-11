//! The arguments of the command line, read by hand, and the usage text that explains them.

use std::ffi::OsString;
use std::path::PathBuf;

/// The usage, printed by `--help` on the standard output and after a mistake on the error output.
pub const USAGE: &str = "\
usage: polaroid [<command>] [flags]

  polaroid alone opens the editor's window on a new file, as `gui` does

  run <file>              runs every node that writes, into the file's output directory
      --locate            when Polars fails, finds the node that failed: each node above the
                          targets is run alone with all above it, so a long chain costs far
                          more than a run
      --verbose           also writes the optimized plan of each writer into the log
      --allow <plugin>    allows the plugin beside the file for this command only
  check <file>            checks the file and prints its faults and the columns of every frame
      --allow <plugin>    as for run
  gui [<file>]            opens the file in the editor's window; with no file, or one that is
                          not there yet, the window opens on a new file that Save writes
      --allow <plugin>    allows the plugin beside the file while the window is open
  hand-over <file>        hands the file's output directory over to polaroid, whatever is in it;
                          a run replaces only its own targets there
  plugins [<file>]        lists the plugins found, for the file or for the user and the program,
                          with what was loaded, what is not allowed, and what is refused and why
  allow <file> <plugin>   allows the plugin beside the file for good, until its library changes

  --help                  prints this
  --version               prints the release, and the version of Polars that pipeline files
                          are for

exit status: 0 done, 1 the file has faults, 2 polaroid was used wrongly, 3 the command failed
user directory: ~/.polaroid, or the directory POLAROID_USER_DIRECTORY names
plugins: beside the file, then in the user directory, then beside the program";

/// A command the arguments ask for.
pub enum Command {
    Run {
        file: PathBuf,
        locate: bool,
        verbose: bool,
        allow: Vec<String>,
    },
    Check {
        file: PathBuf,
        allow: Vec<String>,
    },
    Gui {
        file: Option<PathBuf>,
        allow: Vec<String>,
    },
    HandOver {
        file: PathBuf,
    },
    Plugins {
        file: Option<PathBuf>,
    },
    Allow {
        file: PathBuf,
        plugin: String,
    },
    Help,
    Version,
}

/// Returns the command `arguments` ask for, or what is wrong with them.
pub fn parse(arguments: &[OsString]) -> Result<Command, String> {
    // a double click starts the program with no arguments, and is to open its window
    let Some((first, rest)) = arguments.split_first() else {
        return Ok(Command::Gui {
            file: None,
            allow: Vec::new(),
        });
    };
    match first.to_str() {
        _ if arguments.contains(&"--help".into()) => Ok(Command::Help),
        Some("--version") => Ok(Command::Version),
        Some("run") => {
            let given = given(
                "run",
                rest,
                &[
                    "--locate",
                    "--verbose",
                    "--allow",
                ],
            )?;
            Ok(Command::Run {
                file: one("run", &given.words)?,
                locate: given
                    .set
                    .contains(&"--locate"),
                verbose: given
                    .set
                    .contains(&"--verbose"),
                allow: given.allow,
            })
        }
        Some("check") => {
            let given = given("check", rest, &["--allow"])?;
            Ok(Command::Check {
                file: one("check", &given.words)?,
                allow: given.allow,
            })
        }
        Some("gui") => {
            let given = given("gui", rest, &["--allow"])?;
            Ok(Command::Gui {
                file: at_most_one("gui", &given.words)?,
                allow: given.allow,
            })
        }
        Some("hand-over") => Ok(Command::HandOver {
            file: one("hand-over", &given("hand-over", rest, &[])?.words)?,
        }),
        Some("plugins") => Ok(Command::Plugins {
            file: at_most_one("plugins", &given("plugins", rest, &[])?.words)?,
        }),
        Some("allow") => match given("allow", rest, &[])?
            .words
            .as_slice()
        {
            [file, plugin] => Ok(Command::Allow {
                file: PathBuf::from(file),
                plugin: plugin
                    .to_string_lossy()
                    .into_owned(),
            }),
            [_, _, more, ..] => Err(format!(
                "`allow` takes a pipeline file and a plugin, and `{}` is one more",
                more.display()
            )),
            _ => Err("`allow` takes a pipeline file and the name of a plugin".to_owned()),
        },
        _ => Err(format!("`{}` is not a command", first.display())),
    }
}

/// The arguments of a command: its words, the flags it knows that are set, and the plugins allowed.
struct Given<'a> {
    words: Vec<&'a OsString>,
    set: Vec<&'static str>,
    allow: Vec<String>,
}

/// Returns what `command` is given in `rest` among its `flags`, or a flag it does not know.
fn given<'a>(
    command: &str,
    rest: &'a [OsString],
    flags: &[&'static str],
) -> Result<Given<'a>, String> {
    let mut words = Vec::new();
    let mut set = Vec::new();
    let mut allow = Vec::new();
    let mut arguments = rest.iter();
    while let Some(argument) = arguments.next() {
        match flags
            .iter()
            .find(|flag| argument == **flag)
        {
            Some(&"--allow") => match arguments
                .next()
                .map(|name| name.to_string_lossy())
            {
                Some(name) if !name.starts_with('-') => allow.push(name.into_owned()),
                _ => return Err("`--allow` takes the name of a plugin".to_owned()),
            },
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
    Ok(Given { words, set, allow })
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

/// Returns the pipeline file among the `words` of `command`, which may be given none.
fn at_most_one(
    command: &str,
    words: &[&OsString],
) -> Result<Option<PathBuf>, String> {
    match words {
        [] => Ok(None),
        words => one(command, words).map(Some),
    }
}
