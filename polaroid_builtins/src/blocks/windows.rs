//! Blocks that compute over windows of an index column: rolling, and group_by_dynamic.

use polaroid_core::{Block, Input, Refusal};
use polars::prelude::{
    ClosedWindow,
    DynamicGroupOptions,
    Expr,
    Label,
    LazyFrame,
    RollingGroupOptions,
    StartBy,
};
use schemars::JsonSchema;
use serde::Deserialize;

use super::lengths::{indexed, length, window};

/// Computes `aggs` over the window of `index_column` at each row: as many rows out as in.
#[derive(Deserialize, JsonSchema)]
pub struct Rolling {
    /// The column of times, dates or whole numbers that places each row, sorted within each key.
    pub index_column: Expr,
    /// The length of a window, as Polars writes it: `1h30m`, or `10i` for ten rows.
    pub period: String,
    /// The start of a row's window, from the row's own value; a period before it if left out.
    #[serde(default)]
    pub offset: Option<String>,
    /// The keys: a window holds rows of its own group only.
    #[serde(default)]
    pub group_by: Vec<Expr>,
    /// A column each, computed over the rows of a window.
    pub aggs: Vec<Expr>,
    /// The ends of a window that belong to it; the right end, the row's own value, if left out.
    #[serde(default = "right")]
    pub closed: ClosedWindow,
}

/// Groups the rows into windows of `index_column` and computes `aggs` for each: a row per window.
#[derive(Deserialize, JsonSchema)]
pub struct GroupByDynamic {
    /// The column of times, dates or whole numbers that places each row, sorted within each key.
    pub index_column: Expr,
    /// The step from one window's start to the next, as Polars writes it: `1h`, or `10i` for rows.
    pub every: String,
    /// The length of a window; as long as `every` if left out.
    #[serde(default)]
    pub period: Option<String>,
    /// The distance every window is moved by; none if left out.
    #[serde(default = "unmoved")]
    pub offset: String,
    /// The keys: rows with the same values in all of them get windows of their own.
    #[serde(default)]
    pub group_by: Vec<Expr>,
    /// A column each, computed over the rows of a window.
    pub aggs: Vec<Expr>,
    /// The ends of a window that belong to it; the left end, its start, if left out.
    #[serde(default = "left")]
    pub closed: ClosedWindow,
    /// The value of `index_column` each window is given: its start if left out.
    #[serde(default = "start")]
    pub label: Label,
    /// The start of the first window: a multiple of `every` if left out.
    #[serde(default = "bound")]
    pub start_by: StartBy,
    /// Adds the bounds of each window as the columns `_lower_boundary` and `_upper_boundary`.
    #[serde(default)]
    pub include_boundaries: bool,
}

/// Returns Python's ends of a rolling window, where a row's own value is in its window.
fn right() -> ClosedWindow {
    ClosedWindow::Right
}

/// Returns Python's ends of a dynamic window: its start in it, its end not.
fn left() -> ClosedWindow {
    ClosedWindow::Left
}

/// Returns Python's label of a dynamic window: its start.
fn start() -> Label {
    Label::Left
}

/// Returns Python's start of the first window: a multiple of `every`.
fn bound() -> StartBy {
    StartBy::WindowBound
}

/// Returns no offset, written as a time, which Polars also takes over whole numbers.
fn unmoved() -> String {
    "0ns".to_owned()
}

impl Rolling {
    /// Returns Polars' options of the windows, each length read from its text.
    fn options(&self) -> Result<RollingGroupOptions, Refusal> {
        let period = window(&self.period, "/period")?;
        let offset = match &self.offset {
            Some(offset) => length(offset, "/offset")?,
            None => -period,
        };
        Ok(RollingGroupOptions {
            period,
            offset,
            closed_window: self.closed,
            ..RollingGroupOptions::default()
        })
    }
}

impl GroupByDynamic {
    /// Returns Polars' options of the windows, each length read from its text.
    fn options(&self) -> Result<DynamicGroupOptions, Refusal> {
        let every = window(&self.every, "/every")?;
        let period = match &self.period {
            Some(period) => window(period, "/period")?,
            None => every,
        };
        Ok(DynamicGroupOptions {
            every,
            period,
            offset: length(&self.offset, "/offset")?,
            label: self.label,
            include_boundaries: self.include_boundaries,
            closed_window: self.closed,
            start_by: self.start_by,
            ..DynamicGroupOptions::default()
        })
    }
}

impl Block for Rolling {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn valid(&self) -> Result<(), Refusal> {
        self.options()
            .map(|_| ())
    }

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let options = self.options()?;
        let lengths = [
            ("period", options.period),
            ("offset", options.offset),
        ];
        let (frame, index) = indexed(input, &self.index_column, lengths)?;
        Ok([frame
            .rolling(index, &self.group_by, options)
            .agg(&self.aggs)])
    }
}

impl Block for GroupByDynamic {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn valid(&self) -> Result<(), Refusal> {
        self.options()
            .map(|_| ())
    }

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let options = self.options()?;
        let lengths = [
            ("every", options.every),
            ("period", options.period),
            ("offset", options.offset),
        ];
        let (frame, index) = indexed(input, &self.index_column, lengths)?;
        Ok([frame
            .group_by_dynamic(index, &self.group_by, options)
            .agg(&self.aggs)])
    }
}
