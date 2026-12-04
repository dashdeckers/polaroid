//! The command line's tests: each one runs the binary and pins a rule of the handbook.

mod chain;
mod check;
mod gui;
mod hand_over;
mod plugins;
mod run;
mod usage;

use std::collections::BTreeMap;
use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

/// The result of a test: any error fails it.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// A new directory in the temporary directory, removed when dropped.
struct Scratch(PathBuf);

/// The standard output and the error output the binary printed, and the status it ended with.
#[derive(Debug, PartialEq)]
struct Ran {
    status: Option<i32>,
    out: String,
    err: String,
}

impl Scratch {
    /// Makes a new empty directory in the temporary directory, a different one on every call.
    fn new() -> Result<Scratch> {
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        let call = CALLS.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("polaroid-cli-{}-{call}", std::process::id()));
        fs::create_dir(&path)?;
        Ok(Scratch(path))
    }

    /// Writes `contents` into the file `relative`, making its directories, and returns its path.
    fn write(
        &self,
        relative: &str,
        contents: &str,
    ) -> Result<PathBuf> {
        let path = self
            .0
            .join(relative);
        fs::create_dir_all(
            path.parent()
                .ok_or("a file has a directory")?,
        )?;
        fs::write(&path, contents)?;
        Ok(path)
    }

    /// Writes a pipeline file of this Polars with `fields` at `relative`, and returns its path.
    fn pipeline(
        &self,
        relative: &str,
        fields: Value,
    ) -> Result<PathBuf> {
        let mut file = json!({ "polars": polars::VERSION });
        if let (Some(file), Some(fields)) = (file.as_object_mut(), fields.as_object()) {
            file.extend(fields.clone());
        }
        self.write(relative, &file.to_string())
    }

    /// Links the library of `utils` that cargo built into the directory `relative`, and returns it.
    fn install(
        &self,
        relative: &str,
    ) -> Result<PathBuf> {
        let directory = self
            .0
            .join(relative);
        fs::create_dir_all(&directory)?;
        let library = directory.join(format!("{DLL_PREFIX}polaroid_utils{DLL_SUFFIX}"));
        let built = utils()?;
        fs::hard_link(&built, &library).or_else(|_| fs::copy(&built, &library).map(drop))?;
        Ok(library)
    }

    /// Runs the binary with `arguments`, started in the directory `within` of this one.
    fn polaroid(
        &self,
        within: &str,
        arguments: &[&str],
    ) -> Result<Ran> {
        ran(self
            .command(within)?
            .args(arguments)
            .output()?)
    }

    /// Returns the binary as a command started in `within`, with a user directory of its own.
    fn command(
        &self,
        within: &str,
    ) -> Result<Command> {
        let mut command = Command::new(binary()?);
        command
            .current_dir(self.0.join(within))
            .env("POLAROID_USER_DIRECTORY", self.0.join("user"));
        Ok(command)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

/// Returns what a finished run of the binary printed, and its status.
fn ran(output: Output) -> Result<Ran> {
    Ok(Ran {
        status: output.status.code(),
        out: String::from_utf8(output.stdout)?,
        err: String::from_utf8(output.stderr)?,
    })
}

/// Returns a node `id` of the built-in block `block` that reads `inputs`, with `args`.
fn node(
    id: &str,
    block: &str,
    inputs: Value,
    args: Value,
) -> Value {
    json!({ "id": id, "block": block, "inputs": inputs, "args": args })
}

/// Returns the path of the binary, which cargo names for the tests when they run.
fn binary() -> Result<PathBuf> {
    let binary = std::env::var_os("CARGO_BIN_EXE_polaroid")
        .ok_or("run the tests with cargo test --workspace")?;
    Ok(PathBuf::from(binary))
}

/// Returns the library of `utils` that cargo built beside this test, which it never writes.
fn utils() -> Result<PathBuf> {
    let test = std::env::current_exe()?;
    let deps = test
        .parent()
        .ok_or("the test runs outside cargo's target directory")?;
    let library = deps.join(format!("{DLL_PREFIX}polaroid_utils{DLL_SUFFIX}"));
    match library.is_file() {
        true => Ok(library),
        false => Err(format!(
            "{} is not built: run cargo test --workspace",
            library.display()
        )
        .into()),
    }
}

/// Returns each path under `directory` with the bytes of a file, or nothing for a directory.
fn files(directory: &Path) -> Result<BTreeMap<PathBuf, Option<Vec<u8>>>> {
    let mut found = BTreeMap::new();
    let mut todo = vec![directory.to_path_buf()];
    while let Some(next) = todo.pop() {
        for entry in fs::read_dir(next)? {
            let path = entry?.path();
            let bytes = match path.is_dir() {
                true => {
                    todo.push(path.clone());
                    None
                }
                false => Some(fs::read(&path)?),
            };
            found.insert(path, bytes);
        }
    }
    Ok(found)
}
