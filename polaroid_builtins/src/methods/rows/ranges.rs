//! The methods that make ranges, and the count of business days.

use polars::prelude::*;
use polars_plan::dsl::functions as dsl;

use crate::methods::derive::Payload::{Except, Fields};
use crate::methods::derive::{Namespace, Row};

/// The days that business is done on, from Monday, as Python has them.
pub(super) const WEEK: [bool; 7] = [
    true, true, true, true, true, false, false,
];

/// Returns the rows of `Range` and `Business` outside `.dt`.
#[rustfmt::skip]
pub(super) fn rows() -> Vec<Row> {
    let range = Namespace { name: "", at: "/Function/function/Range" };
    let business = Namespace { name: "", at: "/Function/function/Business" };

    vec![
        business.method("business_day_count", ["start", "end", "holidays"], Fields,
            |_, [start, end, holidays]| dsl::business_day_count(start, end, WEEK, holidays)),

        range.method("date_range",      ["start", "end"],                Except(&["arg_type"]),
            |_, [start, end]| dsl::date_range(Some(start), Some(end), Some(Duration::parse("1d")), None, ClosedWindow::Both)),
        range.method("date_ranges",     ["start", "end"],                Except(&["arg_type"]),
            |_, [start, end]| dsl::date_ranges(Some(start), Some(end), Some(Duration::parse("1d")), None, ClosedWindow::Both)),
        range.method("datetime_range",  ["start", "end"],                Except(&["arg_type"]),
            |_, [start, end]| dsl::datetime_range(Some(start), Some(end), Some(Duration::parse("1d")), None, ClosedWindow::Both, None, None)),
        range.method("datetime_ranges", ["start", "end"],                Except(&["arg_type"]),
            |_, [start, end]| dsl::datetime_ranges(Some(start), Some(end), Some(Duration::parse("1d")), None, ClosedWindow::Both, None, None)),
        range.method("int_range",       ["start", "end"],                Fields,                   |_, [start, end]| int_range(start, end, 1, DataType::Int64))
            .with_default(&["start"], lit(0)),
        range.method("int_ranges",      ["start", "end", "step"],        Fields,
            |_, [start, end, step]| int_ranges(start, end, step, DataType::Int64))
            .with_default(&["start"], lit(0))
            .with_default(&["step"], lit(1)),
        range.method("linear_space",    ["start", "end", "num_samples"], Fields,
            |_, [start, end, num_samples]| linear_space(start, end, num_samples, ClosedInterval::Both)),
        range.method("linear_spaces",   ["start", "end", "num_samples"], Except(&["array_width"]),
            |_, [start, end, num_samples]| linear_spaces(start, end, num_samples, ClosedInterval::Both, false)),
        range.method("time_range",      ["start", "end"],                Fields,
            |_, [start, end]| dsl::time_range(start, end, Duration::parse("1h"), ClosedWindow::Both)),
        range.method("time_ranges",     ["start", "end"],                Fields,
            |_, [start, end]| dsl::time_ranges(start, end, Duration::parse("1h"), ClosedWindow::Both)),
    ]
}
