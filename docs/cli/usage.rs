//! The arguments: the usage, the version, and a mistake that says what is wrong.

use crate::{Ran, Result, Scratch};

/// The usage as a person reads it.
const USAGE: &str = "\
usage: polaroid <command> [flags]

  check <file>            checks the file and prints its faults and the columns of every frame

  --help                  prints this
  --version               prints the version of Polars that pipeline files are for

exit status: 0 done, 1 the file has faults, 2 polaroid was used wrongly
";

#[test]
fn help_prints_the_usage_on_the_standard_output_and_ends_with_0() -> Result {
    let scratch = Scratch::new()?;
    let help = Ran {
        status: Some(0),
        out: USAGE.to_owned(),
        err: String::new(),
    };
    assert_eq!(scratch.polaroid("", &["--help"])?, help);
    Ok(())
}

#[test]
fn version_names_the_polars_that_pipeline_files_are_for() -> Result {
    let scratch = Scratch::new()?;
    let version = Ran {
        status: Some(0),
        out: format!("polaroid for Polars {}\n", polars::VERSION),
        err: String::new(),
    };
    assert_eq!(scratch.polaroid("", &["--version"])?, version);
    Ok(())
}

#[test]
fn a_mistake_in_the_arguments_says_what_is_wrong_prints_the_usage_and_ends_with_2() -> Result {
    let scratch = Scratch::new()?;
    let mistakes: [(&[&str], &str); 6] = [
        (&[], "no command is given"),
        (&["frob"], "`frob` is not a command"),
        (
            &["check", "--verbos", "a.json"],
            "`--verbos` is not a flag of `check`",
        ),
        (
            &["check", "a.json", "--locate"],
            "`--locate` is not a flag of `check`",
        ),
        (&["check"], "`check` takes a pipeline file"),
        (
            &["check", "a.json", "b.json"],
            "`check` takes one pipeline file, and `b.json` is one more",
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
