//! `read_excel`: a sheet of a workbook read into a frame, its header row alone read at a check.

mod cells;
mod header;

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use calamine::{Reader, Sheets, open_workbook};
use polaroid_core::{Block, Input, Refusal};
use polars::prelude::{
    AnyValue,
    Column,
    DataFrame,
    DataType,
    Field,
    IntoLazy,
    LazyFrame,
    OptFlags,
    PolarsError,
    PolarsResult,
    Schema,
    SchemaRef,
    Series,
    UdfSchema,
};
use schemars::JsonSchema;
use serde::Deserialize;

use self::cells::{cell_kind, value};
use self::header::header;
use super::{lacks, zoned};

/// Reads a sheet of a workbook as a frame, every column text unless `schema_overrides` types it.
#[derive(Deserialize, JsonSchema)]
pub struct ReadExcel {
    /// The `.xlsx`, `.xlsm` or `.xlsb` file; a relative path starts at the pipeline's directory.
    pub path: PathBuf,
    /// The sheet by its name; the first sheet if left out.
    #[serde(default)]
    pub sheet_name: Option<String>,
    /// The row of the names, counted from 0; the first row with a value if left out.
    #[serde(default)]
    pub header_row: Option<u32>,
    /// A type for each column it names; the column's cells are cast to it at the run.
    #[serde(default)]
    pub schema_overrides: BTreeMap<String, DataType>,
}

/// A workbook open for reading.
type Book = Sheets<BufReader<File>>;

/// The refusal of a path that is not of a workbook this block reads.
const KINDS: &str = "a workbook ends in `.xlsx`, `.xlsm` or `.xlsb`; `.xls` and `.ods` are not \
                     read, since their header cannot be read without every row";

/// Returns the extension of `path` in lower case, which names the kind of workbook.
fn kind(path: &Path) -> Option<String> {
    path.extension()
        .and_then(OsStr::to_str)
        .map(str::to_ascii_lowercase)
}

/// Opens the workbook at `path` as the kind its extension names, never by trying each kind.
fn open(path: &Path) -> Result<Book, calamine::Error> {
    match kind(path).as_deref() {
        Some("xlsb") => open_workbook(path)
            .map(Sheets::Xlsb)
            .map_err(calamine::Error::Xlsb),
        _ => open_workbook(path)
            .map(Sheets::Xlsx)
            .map_err(calamine::Error::Xlsx),
    }
}

/// Refuses at `/path` with calamine's error.
fn broken(error: impl fmt::Display) -> Refusal {
    Refusal::at("/path", format!("the workbook cannot be read: {error}"))
}

/// Returns the columns of `sheet` below `row`: built as text when text or mixed, then cast.
fn rows(
    path: &Path,
    sheet: &str,
    row: u32,
    columns: &[(u32, Field)],
) -> PolarsResult<DataFrame> {
    let failed = |e: calamine::Error| PolarsError::ComputeError(e.to_string().into());
    let mut book = open(path).map_err(failed)?;
    let is_1904 = match &book {
        Sheets::Xlsx(book) => book.has_1904_epoch(),
        Sheets::Xlsb(book) => book.has_1904_epoch(),
        _ => false,
    };
    let range = book
        .worksheet_range(sheet)
        .map_err(failed)?;
    let end = range
        .end()
        .map_or(0, |(last, _)| last + 1);
    let kept: Vec<u32> = (row.saturating_add(1)..end).collect();
    let columns = columns
        .iter()
        .map(|(c, field)| {
            let values: Vec<AnyValue> = kept
                .iter()
                .map(|r| value(range.get_value((*r, *c)), is_1904))
                .collect();
            let mut kinds = values
                .iter()
                .filter_map(cell_kind);
            let mixed = kinds
                .next()
                .is_some_and(|first| kinds.any(|other| other != first));
            let built = match mixed || field.dtype == DataType::String {
                true => Series::from_any_values_and_dtype(
                    field.name.clone(),
                    &values,
                    &DataType::String,
                    false,
                ),
                false => Series::from_any_values(field.name.clone(), &values, false),
            };
            built?
                .strict_cast(&field.dtype)
                .map(Column::from)
        })
        .collect::<PolarsResult<Vec<Column>>>()?;
    DataFrame::new(kept.len(), columns)
}

impl ReadExcel {
    /// Returns the sheet to read: the one named, or the first.
    fn sheet(
        &self,
        book: &Book,
    ) -> Result<String, Refusal> {
        let names = book.sheet_names();
        match &self.sheet_name {
            Some(name) if names.contains(name) => Ok(name.clone()),
            Some(name) => {
                let has = names.join("`, `");
                let why = format!("there is no sheet `{name}`: the workbook has `{has}`");
                Err(Refusal::at("/sheet_name", why))
            }
            None => names
                .into_iter()
                .next()
                .ok_or_else(|| Refusal::at("/path", "the workbook has no sheet")),
        }
    }
}

impl Block<0, 1> for ReadExcel {
    const INPUTS: [&'static str; 0] = [];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    /// Refuses a path of another kind than a workbook it reads, and a zone Polars cannot parse.
    fn valid(&self) -> Result<(), Refusal> {
        if !matches!(kind(&self.path).as_deref(), Some("xlsx" | "xlsm" | "xlsb")) {
            return Err(Refusal::at("/path", KINDS));
        }
        zoned(&self.schema_overrides)
    }

    fn reads(&mut self) -> Vec<(&mut PathBuf, bool)> {
        vec![(&mut self.path, false)]
    }

    fn plan(
        &self,
        _: [Input; 0],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let mut book = open(&self.path).map_err(broken)?;
        let sheet = self.sheet(&book)?;
        let (row, names) = header(&mut book, &sheet, self.header_row)?;
        lacks(&self.schema_overrides, |name| {
            names
                .iter()
                .any(|(_, named)| named == name)
        })?;
        let columns: Vec<(u32, Field)> = names
            .into_iter()
            .map(|(c, name)| {
                let dtype = self
                    .schema_overrides
                    .get(name.as_str())
                    .cloned()
                    .unwrap_or(DataType::String);
                (c, Field::new(name, dtype))
            })
            .collect();
        let schema: SchemaRef = Arc::new(Schema::from_iter(
            columns
                .iter()
                .map(|(_, field)| field.clone()),
        ));
        let path = self.path.clone();
        let read = move |_: DataFrame| rows(&path, &sheet, row, &columns);
        let told: Arc<dyn UdfSchema> = Arc::new(move |_: &Schema| Ok(schema.clone()));
        let fresh = DataFrame::empty().lazy();
        Ok([fresh.map(read, OptFlags::empty(), Some(told), Some("read_excel"))])
    }
}
