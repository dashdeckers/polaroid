// The chapter of the utils: the kernels of polars-list-utils over list columns, in plain Rust.
#import "figures.typ": *

= Utils <utils>

The crate `polaroid_utils` has the kernels of polars-list-utils 2.0.0, ported from that package's
Rust into plain, safe Rust: no Python, no foreign calls, no `unsafe`. A kernel computes over list
columns, such as a statistic of the values of each row or of each position over a group. The
Python package is to become a thin wrapper over a plugin made from this crate, and polaroid will
call the same kernels. The crate does not use the core.

- *The behaviour is that of release 2.0.0.* Its rules were settled there, so the port keeps
  them, and every error text of 2.0.0 word for word. Two texts are new: "agg_slices expects
  exactly 2 inputs, got 1", where 2.0.0 would have panicked, and the text for a `list_length` of
  0 (see `agg_lists` below). At run time the index column of `agg_slices` is now called
  "agg_slices: index_column" where 2.0.0 said "input", but plan time refuses such a column
  first. Where `agg_lists` differs from 2.0.0 is listed at the end of its section.
- *A kernel is a struct of its kwargs,* the arguments of a call that are not columns, with the
  names the Python functions give them.
- *Missing data is skipped by the aggregations,* and an empty list is a selection of none.
- *What can be refused from the dtypes alone is refused at plan time,* before a row is read.

The crate is built piece by piece. Today it has the statistics, the ranges, the `Kernel` trait and
the kernels `agg_slices` and `agg_lists`. The other kernels (`apply_interp`, `apply_butterworth`,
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
- *Of a selection of none every statistic is null, but `count` is 0 and `sum` follows `empty`:*
  `Empty::Null`, the Python package's default, makes it null, since summing nothing is not
  knowing, and `Empty::Zero` makes it 0, as Polars does. `empty` changes nothing else.
  #example("utils/statistic.rs", "of_a_selection_of_none_every_statistic_is_null_but_count_is_zero_and_sum_follows_empty")
- *A sum adds the values in order, starting from +0.0,* in f64 and with no compensation for
  rounding, so a sum or a mean of a lone -0.0 is +0.0. A mean is the sum divided by the count.
- *`std` takes two passes:* the mean first, then the squares of the distances from it.
- *Of equal values, `min`, `max` and `median` keep the first,* which shows only in the sign of a
  zero: the median sorts stably.
- *An even median is the midpoint of the two middle values, as Polars computes it,* which is
  infinite or NaN where the values are.
  #example("utils/statistic.rs", "an_even_median_is_the_midpoint_of_the_two_middle_values_as_polars_has_it")

#note(kind: "Polars")[
  Python's Polars 1.44 changed `min` and `max` to keep the last of equal values, and the Polars of
  this workspace, Rust's 0.55.2, keeps the last too, in both engines. The crate keeps the first,
  as Polars did through 1.43 and as the stable median does.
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

== `agg_lists`

`agg_lists` aggregates over rows: Polars calls it once per group with all the rows of the group,
and it returns one list, whose element $n$ is the statistic of element $n$ of every list in the
group. Its kwargs are those the Python function sends, and its kind is `Kind::ReturnsScalar`. Its
statistics are `Aggregation::apply` with the same `Empty` that `agg_slices` uses, so every rule of
the statistics above holds for it too.

#snip("../polaroid_utils/src/agg_lists.rs", item("AggLists"))

- *Element $n$ of the result is the aggregation of element $n$ of every list in the group.*
  #example("utils/agg_lists.rs", "element_n_of_the_result_is_the_aggregation_of_element_n_of_every_list_in_the_group")
- *A row shorter than `list_length` contributes nulls at its missing positions,* and a null row
  contributes nothing. A position that ends up with nothing is a selection of none: null, but
  `count` is 0 and `sum` follows `empty`.
  #example("utils/agg_lists.rs", "rows_shorter_than_list_length_contribute_nulls_at_the_missing_positions")
- *An empty group gives `list_length` positions, each a selection of none, never a null list.* So
  does a group that a filter inside the aggregation leaves empty. A frame of no rows gives no
  groups in `group_by`, and in `select` one list of `list_length` selections of none.
- *The kernel keeps only the positions that a row reaches,* and every position past them is a
  selection of none, so a `list_length` far past the rows costs no more than its result. That
  result is `list_length` values long, and a `list_length` whose list the memory cannot take is
  refused before the list is made.
- *Down a group, `agg_lists` gives what `agg_slices` gives along a row,* for every aggregation and
  either `empty`, with NaN and nulls among the values.
- *Under `strict`, a row with a value past `list_length` is refused,* with its length and no row
  number: "agg_lists: a row has list length 3 with non-null values past list_length=2
  (strict=true)". NaN is a value. A tail of nulls passes, since cutting it loses
  nothing, and without `strict` a long row is cut.
  #example("utils/agg_lists/strict.rs", "under_strict_a_row_with_a_value_past_list_length_is_refused_with_its_length_and_no_row")
- *An Array must be as wide as `list_length`,* with or without `strict`, and is refused at plan
  time if it is not: "agg_lists: list_length=3 does not match the Array width 2".
- *The result is in the container of the input:* a List gives a List of `list_length` values, and
  an Array an Array of that width. The values keep the float dtype of the input, and `count` is
  UInt32.
- *In a query,* `group_by().agg` gives one list per group, `select` takes the whole column as one
  group and gives one row, `with_columns` gives that one list to every row, and `over` gives
  every row the list of its group, in both engines.
  #example("utils/agg_lists/queries.rs", "over_a_key_every_row_gets_the_list_of_its_group_in_both_engines")

Release 2.0.0 built `agg_lists` in Python, from one Polars aggregation per position. The kernel
uses the crate's statistics instead, as 2.0.0's `agg_slices` did. Every difference from 2.0.0 is
in this list:

- an Array gives an Array;
- a Float32 sum is computed in f64 and rounded once;
- a sum or a mean adds in order with no compensation, where Polars compensates its rounding, so
  the rows `[1e16]`, `[1]`, `[1]`, `[-1e16]` sum to 0, where Polars gives 2;
- a sum or a mean of a lone -0.0 is +0.0, where Polars keeps -0.0;
- `std` takes two passes, so ten rows of `[0.1]` have a `std` of about $1.5 dot 10^(-17)$, where
  Polars gives 0;
- of equal values `min` and `max` keep the first, where Polars keeps the last;
- a `list_length` of 0, which Python refuses with "list_length must be at least 1, got 0", is
  refused by the kernel too, as "agg_lists: list_length must be at least 1, got 0".

#example("utils/agg_lists/arithmetic.rs", "a_sum_and_a_mean_add_the_values_in_order_so_1e16_1_1_and_minus_1e16_sum_to_zero")

#note(kind: "Polars 0.55.2")[
  Before it calls the kernel, Polars copies the rows of each group into a new column, even rows
  that lie together in the frame, so the aggregation holds one more copy of its input while it
  runs. The streaming engine has no streaming form of such a function. With keys it does not know
  to be sorted, it runs the whole `group_by` in the in-memory engine (an `in-memory-map` node), and
  `over` too; with keys sorted earlier in the query it runs a `sorted-group-by` on each part of the
  rows. A `select` runs as one `columnar-function` over the whole column. The results are the same
  in both engines, and the result is named after its input.
]
