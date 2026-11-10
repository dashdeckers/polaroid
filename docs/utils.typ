// The chapter of the utils: the kernels of polars-list-utils over list columns, in plain Rust.
#import "figures.typ": *

= Utils <utils>

The crate `polaroid_utils` has the kernels of polars-list-utils 2.0.0, ported from that package's
Rust into plain, safe Rust: no Python, no foreign calls, no `unsafe`. A kernel computes over list
columns, one row at a time, such as a statistic of the values of each row. The Python package is
to become a thin wrapper over a plugin made from this crate, and polaroid will call the same
kernels. The crate does not use the core.

- *The behaviour is that of release 2.0.0.* Its rules were settled there, so the port keeps
  them, and every error text a user can meet word for word.
- *A kernel is a struct of its kwargs,* the arguments of a call that are not columns, with the
  names the Python functions give them.
- *Missing data is skipped by the aggregations,* and an empty list is a selection of none.
- *What can be refused from the dtypes alone is refused at plan time,* before a row is read.

The crate is built piece by piece. Today it has the statistics, the ranges, the `Kernel` trait and
the kernel `agg_slices`. The other kernels (`agg_lists`, `apply_interp`, `apply_butterworth`,
`apply_fft`, `zip_binary`, `cum_agg_runs`) and the plugin follow.

Each rule below is held by a test in `docs/utils`, named after the rule. Many of them are the
Python package's own tests, carried over.

== Kernels

`Kernel` is the trait every kernel implements. `field` returns the output's field from the inputs'
fields when a query is planned; `call` returns the output column from the input columns when it
runs. `Kind` says how Polars may call a kernel, and a caller passes it on to Polars as the flags of
the plugin: an elementwise kernel may be called on any part of the rows, and a kernel that returns
a scalar is called once on all rows of a group.

#snip("../polaroid_utils/src/kernel.rs", item("Kind"), item("Kernel"))

- *`field` and `call` agree:* the dtype planned is the dtype of the rows, in either engine of
  Polars. The tests run a kernel inside a query through a small adapter that calls `field` and
  `call` as Polars calls a plugin.
- *A kernel takes exactly its inputs,* and refuses another number with the kernel's name.
- *An input of one row is a literal and is broadcast* over the rows of the others; any other
  length that differs is refused.
  #example("utils/agg_slices/queries.rs", "an_input_of_one_row_is_broadcast_over_the_rows_of_the_other")

== Statistics

`Aggregation` is the statistic a kernel computes over a selection of values: `sum`, `mean`,
`median`, `std`, `min`, `max`, `delta` (the largest less the smallest) and `count`. kwargs name it
in lower case, and any other name is refused. `Aggregation::apply` computes it over a slice of
values, in f64.

- *NaN poisons `sum`, `mean` and `std`, is skipped by `min`, `max` and `delta`, and sorts last for
  `median`,* as Polars has it; values that are all NaN give NaN. *`count` counts NaN,* since it
  is a value. A null value never reaches a statistic: the kernel drops it first.
  #example("utils/statistic.rs", "values_that_are_all_nan_give_nan_for_every_statistic_but_count")
- *`std` is the sample standard deviation,* with ddof 1, and null below two values.
- *Of no values every statistic is null, but `count` is 0 and `sum` follows `empty`:* `Empty::Null`,
  the default, makes it null, since summing nothing is not knowing, and `Empty::Zero` makes it 0,
  as Polars does. `empty` changes nothing else.
  #example("utils/statistic.rs", "of_no_values_every_statistic_is_null_but_count_is_zero_and_sum_follows_empty")
- *A sum starts from +0.0,* so a sum or a mean of -0.0 alone is +0.0, as in Polars.
- *Of equal values, `min`, `max` and `median` keep the first,* which shows only in the sign of a
  zero: the median sorts stably.
- *An even median is the midpoint of the two middle values, as Polars computes it,* which is
  infinite or NaN where the values are.
  #example("utils/statistic.rs", "an_even_median_is_the_midpoint_of_the_two_middle_values_as_polars_has_it")

#note(kind: "Polars")[
  Python's Polars 1.44 changed `min` and `max` to keep the last of equal values. The crate keeps
  the first, as Polars did through 1.43 and as the stable median does.
]

== Ranges

A `Range` selects indices between a lower and an upper value, each with its `Bound`, closed or
open. kwargs write it as two values, `[2, 4]`, which are both closed, or as two bounds,
`[[2, "closed"], [4, "open"]]`. A whole number is read as a float.

- *A closed bound takes in its value and an open bound leaves it out.*
  #example("utils/range.rs", "a_closed_bound_takes_in_its_value_and_an_open_bound_leaves_it_out")
- *NaN is in no range, a range with a NaN bound has no index, and neither has a range whose lower
  value is above its upper.* Such a range is a selection of none, not a mistake.
  #example("utils/range.rs", "infinite_bounds_take_in_every_index_but_nan_and_a_nan_bound_takes_in_none")

The Python package refuses a NaN bound and an inverted range by default (`strict=True`) when the
expression is made, before any kwargs reach the kernel. That check stays in Python: a caller from
Rust gets the selection of none.

== Lists, Arrays and dtypes

A list column is a List, or an Array of a fixed width; a kernel reads both and computes in f64.

- *The values are Float32 or Float64; any other inner dtype is refused at plan time,* with the
  input's name: "agg_slices: value_column must have a Float32 or Float64 inner dtype, got
  list[i64]". A column that is no list is refused too.
  #example("utils/agg_slices/dtypes.rs", "an_inner_dtype_that_is_not_a_float_is_refused_at_plan_time_naming_the_input")
- *An Array of width zero is refused at plan time, at any depth,* because Polars panics when it
  slices one; a List of empty lists is fine.
- *Two Arrays that must be as long as each other are refused at plan time if their widths
  differ.* A List beside an Array is checked row by row.
  #example("utils/agg_slices/dtypes.rs", "two_arrays_of_different_widths_are_refused_and_a_list_beside_an_array_is_not")
- *An Array gives what the same List gives.*
- *The result keeps the float dtype of the values, and `count` is UInt32,* Polars' dtype of a
  count. *Float32 values are computed in f64 and rounded once,* at the end.
  #example("utils/agg_slices/dtypes.rs", "float32_values_are_aggregated_in_f64_and_rounded_once")

== `agg_slices`

`agg_slices` takes a value column and an index column of lists, pairs them element by element,
and gives per row one statistic of the values whose index is in an included range and in no
excluded one. Its kwargs are those the Python function sends.

#snip("../polaroid_utils/src/agg_slices.rs", item("AggSlices"))

- *An index in two included ranges counts once, and an index in an excluded range never.*
  #example("utils/agg_slices.rs", "an_index_in_two_included_ranges_counts_once_and_one_in_an_excluded_range_never")
- *With no included ranges every index but NaN is in,* and the excluded ranges carve it up.
- *A selection of none is null, but `count` is 0 and `sum` follows `empty`,* and *an empty list is
  a selection of none,* the same question with nothing in it.
  #example("utils/agg_slices.rs", "a_selection_of_none_is_null_but_count_is_zero_and_sum_follows_empty")
- *A null value or index drops its pair, not the row, and a null row stays null whatever `empty`
  says.* So `empty: "zero"` is not `fill_null(0)`: it fills a selection of none, never a missing
  row.
  #example("utils/agg_slices.rs", "a_null_value_or_index_drops_its_pair_and_a_null_row_stays_null_whatever_empty_says")
- *A value list and an index list of two lengths are refused,* with both lengths and no row
  number: Polars hands a kernel one part of the rows at a time, so a row number would point at the
  wrong row. "agg_slices: value and index lists differ in length (3 vs 2)".
- *`empty: "zero"` gives what Polars gives* for the same values exploded, filtered by the range and
  summed per row.
- *A query gives the same rows in memory and streaming,* where Polars hands the kernel the rows in
  parts.
