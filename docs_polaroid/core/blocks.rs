//! Small blocks of the tests' own, and a registry of them, for the tests of every later piece.

mod counts;
mod panics;
mod registry;
mod writing;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use polaroid_core::{Block, Input, Refusal, globbed};
use polars::prelude::*;
use schemars::JsonSchema;
use serde::Deserialize;

pub use self::counts::{Counts, calls};
pub use self::panics::Panics;
pub use self::registry::registry;
pub use self::writing::{SaveCsv, Scratch, WriteCsv, WriteEach, sunk};

/// Makes a frame of whole numbers, one column for each entry, in the order of their names.
#[derive(Deserialize, JsonSchema)]
pub struct Rows {
    pub columns: BTreeMap<String, Vec<i64>>,
}

/// Reads a CSV file with one column `n`, and tells Polars so, so that a check reads no file.
#[derive(Deserialize, JsonSchema)]
pub struct Scan {
    pub path: PathBuf,
}

/// Makes one row with the path it reads, as the core handed it over after the join.
#[derive(Deserialize, JsonSchema)]
pub struct Echo {
    pub path: PathBuf,
    #[serde(default)]
    pub plain: bool,
}

/// Keeps the rows for which every predicate is true.
#[derive(Deserialize, JsonSchema)]
pub struct Filter {
    pub predicates: Vec<Expr>,
}

/// Joins two frames on one column, keeping the rows found in both.
#[derive(Deserialize, JsonSchema)]
pub struct Join {
    pub on: String,
}

/// Splits the rows by a predicate into those kept and those dropped.
#[derive(Deserialize, JsonSchema)]
pub struct Split {
    pub predicate: Expr,
}

impl Block<0, 1> for Rows {
    const INPUTS: [&'static str; 0] = [];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        _: [Input; 0],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let columns = self
            .columns
            .iter()
            .map(|(name, values)| Column::new(name.into(), values))
            .collect();
        Ok([DataFrame::new_infer_height(columns)?.lazy()])
    }
}

impl Block<0, 1> for Scan {
    const INPUTS: [&'static str; 0] = [];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn reads(&mut self) -> Vec<(&mut PathBuf, bool)> {
        let glob = globbed(&self.path);
        vec![(&mut self.path, glob)]
    }

    fn plan(
        &self,
        _: [Input; 0],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let columns = Schema::from_iter([Field::new(
            "n".into(),
            DataType::Int64,
        )]);
        let reader = LazyCsvReader::new(polars_path(&self.path)).with_schema(Some(columns.into()));
        Ok([reader.finish()?])
    }
}

impl Block<0, 1> for Echo {
    const INPUTS: [&'static str; 0] = [];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn reads(&mut self) -> Vec<(&mut PathBuf, bool)> {
        let glob = !self.plain && globbed(&self.path);
        vec![(&mut self.path, glob)]
    }

    fn plan(
        &self,
        _: [Input; 0],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let path = self
            .path
            .to_string_lossy();
        Ok([df!("path" => [path.as_ref()])?.lazy()])
    }
}

impl Block for Filter {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn valid(&self) -> Result<(), Refusal> {
        match self
            .predicates
            .is_empty()
        {
            true => Err(Refusal::at("/predicates", "a filter needs a predicate")),
            false => Ok(()),
        }
    }

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let kept = self
            .predicates
            .iter()
            .cloned()
            .fold(input.frame, LazyFrame::filter);
        Ok([kept])
    }
}

impl Block<2, 1> for Join {
    const INPUTS: [&'static str; 2] = ["left", "right"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [left, right]: [Input; 2],
    ) -> Result<[LazyFrame; 1], Refusal> {
        if let Some(side) = [
            ("left", &left),
            ("right", &right),
        ]
        .into_iter()
        .find(|(_, input)| {
            !input
                .columns
                .contains(&self.on)
        })
        .map(|(side, _)| side)
        {
            let why = format!("the {side} frame has no column `{}`", self.on);
            return Err(Refusal::at("/on", why));
        }
        let on = [col(self.on.as_str())];
        let joined = left
            .frame
            .join(right.frame, on.clone(), on, JoinArgs::new(JoinType::Inner));
        Ok([joined])
    }
}

impl Block<1, 2> for Split {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 2] = ["kept", "dropped"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 2], Refusal> {
        let kept = input
            .frame
            .clone()
            .filter(
                self.predicate
                    .clone(),
            );
        let dropped = input.frame.filter(
            self.predicate
                .clone()
                .not(),
        );
        Ok([kept, dropped])
    }
}

/// Returns `rows` as an input: its plan and its columns.
pub fn input(rows: &DataFrame) -> Input {
    Input {
        frame: rows.clone().lazy(),
        columns: rows
            .schema()
            .clone(),
    }
}

/// Returns a frame with the numbers 1 to 3 in `n`.
pub fn three() -> PolarsResult<DataFrame> {
    df!("n" => [1i64, 2, 3])
}

/// Returns the rows of the CSV file at `path`.
pub fn csv(path: &Path) -> PolarsResult<DataFrame> {
    LazyCsvReader::new(polars_path(path))
        .finish()?
        .collect()
}

/// Returns `path` as Polars names a path.
pub fn polars_path(path: &Path) -> PlRefPath {
    PlRefPath::new(
        path.to_string_lossy()
            .as_ref(),
    )
}
