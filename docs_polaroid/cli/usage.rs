//! The arguments: the usage, the version, and a mistake that says what is wrong.

use crate::{Ran, Result, Scratch};

/// The usage as a person reads it.
const USAGE: &str = "\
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
plugins: beside the file, then in the user directory, then beside the program
";

#[test]
fn help_prints_the_usage_on_the_standard_output_and_ends_with_0() -> Result {
    let scratch = Scratch::new()?;
    let help = Ran {
        status: Some(0),
        out: USAGE.to_owned(),
        err: String::new(),
    };
    for arguments in [
        &["--help"][..],
        &["check", "--help"],
        &["--help", "frob", "x"],
    ] {
        assert_eq!(scratch.polaroid("", arguments)?, help);
    }
    Ok(())
}

#[test]
fn version_names_the_release_and_the_polars_that_pipeline_files_are_for() -> Result {
    let scratch = Scratch::new()?;
    let version = Ran {
        status: Some(0),
        out: format!(
            "polaroid {} for Polars {}\n",
            env!("CARGO_PKG_VERSION"),
            polars::VERSION
        ),
        err: String::new(),
    };
    assert_eq!(scratch.polaroid("", &["--version"])?, version);
    assert_eq!(scratch.polaroid("", &["--version", "check", "x"])?, version);
    Ok(())
}

#[test]
fn a_mistake_in_the_arguments_says_what_is_wrong_prints_the_usage_and_ends_with_2() -> Result {
    let scratch = Scratch::new()?;
    let mistakes: [(&[&str], &str); 17] = [
        (&["frob"], "`frob` is not a command"),
        (
            &["run", "--verbos", "a.json"],
            "`--verbos` is not a flag of `run`",
        ),
        (
            &["check", "a.json", "--locate"],
            "`--locate` is not a flag of `check`",
        ),
        (
            &[
                "hand-over",
                "--verbose",
                "a.json",
            ],
            "`--verbose` is not a flag of `hand-over`",
        ),
        (&["check", "-x.json"], "`-x.json` is not a flag of `check`"),
        (&["check", "-"], "`-` is not a flag of `check`"),
        (&["run", "--locate"], "`run` takes a pipeline file"),
        (
            &["check", "a.json", "--allow"],
            "`--allow` takes the name of a plugin",
        ),
        (
            &[
                "run",
                "--allow",
                "--verbose",
                "a.json",
            ],
            "`--allow` takes the name of a plugin",
        ),
        (
            &[
                "check",
                "--allow=utils",
                "a.json",
            ],
            "`--allow=utils` is not a flag of `check`",
        ),
        (
            &["plugins", "a.json", "b.json"],
            "`plugins` takes one pipeline file, and `b.json` is one more",
        ),
        (
            &["allow", "a.json"],
            "`allow` takes a pipeline file and the name of a plugin",
        ),
        (
            &[
                "allow", "a.json", "utils", "c",
            ],
            "`allow` takes a pipeline file and a plugin, and `c` is one more",
        ),
        (&["check"], "`check` takes a pipeline file"),
        (
            &["gui", "a.json", "b.json"],
            "`gui` takes one pipeline file, and `b.json` is one more",
        ),
        (
            &["gui", "--locate", "a.json"],
            "`--locate` is not a flag of `gui`",
        ),
        (
            &[
                "hand-over",
                "a.json",
                "b.json",
            ],
            "`hand-over` takes one pipeline file, and `b.json` is one more",
        ),
    ];
    for (arguments, wrong) in mistakes {
        let said = Ran {
            status: Some(2),
            out: String::new(),
            err: format!("{wrong}\n{USAGE}"),
        };
        assert_eq!(scratch.polaroid("", arguments)?, said);
    }
    Ok(())
}

#[test]
fn a_file_whose_name_begins_with_a_dash_is_given_with_its_directory() -> Result {
    let scratch = Scratch::new()?;
    scratch.pipeline("-x.json", serde_json::json!({ "nodes": [] }))?;
    let ran = scratch.polaroid("", &["check", "./-x.json"])?;
    assert_eq!((ran.status, ran.err.as_str()), (Some(0), ""));
    Ok(())
}
