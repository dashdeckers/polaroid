// The chapter of the utils: the kernels of polars-list-utils over list columns, in plain Rust.
#import "figures.typ": *

= Utils <utils>

The crate `polaroid_utils` has the kernels of polars-list-utils 2.0.0, ported from that package's
Rust into plain, safe Rust with no Python. A kernel computes over list columns, such as a
statistic of the values of each row or of each position over a group. The crate is also a kernel
library that Polars loads as a plugin (@plugin): the Python package is to become a thin wrapper
over it, and polaroid calls the same kernels through `polaroid_library` (@library). Its one
module of forwarders, `exports.rs`, is the only `unsafe` code in it. The crate does not use the
core.

- *The behaviour is that of release 2.0.0.* Its rules were settled there, so the port keeps
  them, and every error text of 2.0.0 word for word. The few places where it differs are listed
  at the end of the chapter.
- *A kernel is a struct of its kwargs,* the arguments of a call that are not columns, with the
  names the Python functions give them.
- *Missing data is skipped by the aggregations,* and an empty list is a selection of none. *The
  transforms null a row with missing data,* and refuse an empty list. *`zip_binary` and
  `cum_agg_runs` keep each element in its place,* as Polars does along a column.
- *What can be refused from the dtypes alone is refused at plan time,* before a row is read.

The crate has all seven kernels of 2.0.0, and each gives through the library what it gives
directly, in both engines of Polars. Each rule below is held by a test in `docs/utils`, named
after the rule. Many of them are the Python package's own
tests, carried over.

== Kernels

`Kernel` is the trait every kernel implements, and `Kind` says how Polars may call a kernel; both
live in `polaroid_plugin`, with the boundary that a library's kernels are called through, and
@plugin shows them. `field` returns the output's field from the inputs' fields when a query is
planned; `call` returns the output column from the input columns when it runs.

- *`field` and `call` agree:* the dtype planned is the dtype of the rows, in either engine of
  Polars. Most tests run a kernel inside a query through a small adapter that calls `field` and
  `call` as Polars calls a plugin; those in `docs/utils/plugin/` call the library itself.
- *A kernel takes exactly its inputs,* and refuses another number with the kernel's name.
- *An input of one row is a literal and is broadcast* over the rows of the others; any other
  length that differs is refused.
  #example("utils/agg_slices/queries.rs", "an_input_of_one_row_is_broadcast_over_the_rows_of_the_other")

The kernels, each a struct whose fields are its kwargs:

#{
  set par(justify: false)
  set text(size: 9pt)
  table(
    columns: (auto, 1fr, 1.6fr, 1.2fr),
    stroke: (x, y) => if y == 0 { (bottom: 0.6pt + faint) } else { (bottom: 0.3pt + faint.lighten(60%)) },
    inset: (x: 5pt, y: 4pt),
    table.header([*kernel*], [*inputs*], [*output*], [*kwargs*]),
    [`agg_slices`], [`value_column`, `index_column`], [per row one value of the values' float dtype,
      UInt32 for `count`], [`aggregation`, `slices_include`, `slices_exclude`, `empty`],
    [`agg_lists`], [`list_column`], [per group one list of `list_length` values, in the input's
      container; its kind is `Kind::ReturnsScalar`], [`list_length`, `aggregation`, `empty`,
      `strict`],
    [`apply_interp`], [`x_column`, `y_column`, `xp_column`], [per row one value at each point of
      `xp`, in the container of `xp` with the float dtype of `y`], [`strict`],
    [`apply_butterworth`], [`signal_column`], [per row the filtered signal, in the signal's
      container and float dtype], [`sample_rate`, `min_freq`, `max_freq`, `filter_order`],
    [`apply_fft`], [`signal_column`], [per row the `N/2 + 1` bins from DC to Nyquist of `N`
      samples; an Array of width `w` gives one of `w/2 + 1`], [`sample_rate`, `window`, `scaling`],
    [`zip_binary`], [`left_column`, `right_column`], [per row the operator of each pair of
      elements: floats for arithmetic, Booleans otherwise; an Array only of two Arrays], [`op`],
    [`cum_agg_runs`], [`value_column`, `gate_column`], [per row at each position the aggregation
      of its run so far, in the values' container and float dtype, UInt32 for `count`],
      [`aggregation`, `outside`],
  )
}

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

- *The values are Float32 or Float64, and the gate of `cum_agg_runs` and the operands of `and` and
  `or` are Booleans; any other inner dtype is refused at plan time,* with the input's name:
  "agg_slices: value_column must have a Float32 or Float64 inner dtype, got list[i64]". A column
  that is no list is refused too.
  #example("utils/agg_slices/dtypes.rs", "an_inner_dtype_that_is_not_a_float_is_refused_at_plan_time_naming_the_input")
- *An Array of width zero is refused at plan time, at any depth,* because Polars panics when it
  slices one; a List of empty lists is fine.
- *Two Arrays that must be as long as each other are refused at plan time if their widths
  differ.* A List beside an Array is checked row by row.
  #example("utils/agg_slices/dtypes.rs", "two_arrays_of_different_widths_are_refused_and_a_list_beside_an_array_is_not")
- *An Array gives what the same List gives.*
- *The result keeps the float dtype of the values, and `count` is UInt32,* Polars' dtype of a
  count; `zip_binary` has its own rule, below. *Float32 values are computed in f64 and rounded
  once,* at the end.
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
the statistics above holds for it too. Release 2.0.0 built `agg_lists` in Python from Polars'
aggregations, so some of its results differ from 2.0.0's; they are listed at the end of the
chapter.

#snip("../polaroid_utils/src/agg_lists.rs", item("AggLists"))

- *Element $n$ of the result is the aggregation of element $n$ of every list in the group.*
  #example("utils/agg_lists.rs", "element_n_of_the_result_is_the_aggregation_of_element_n_of_every_list_in_the_group")
- *A row shorter than `list_length` contributes nulls at its missing positions,* and a null row
  contributes nothing. A position that ends up with nothing is a selection of none.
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
  an Array an Array of that width.
- *In a query,* `group_by().agg` gives one list per group, `select` takes the whole column as one
  group and gives one row, `with_columns` gives that one list to every row, and `over` gives
  every row the list of its group, in both engines.
  #example("utils/agg_lists/queries.rs", "over_a_key_every_row_gets_the_list_of_its_group_in_both_engines")

#note(kind: "Polars 0.55.2")[
  Before it calls the kernel, Polars copies the rows of each group into a new column, even rows
  that lie together in the frame, so the aggregation holds one more copy of its input while it
  runs. The streaming engine has no streaming form of such a function. With keys it does not know
  to be sorted, it runs the whole `group_by` in the in-memory engine (an `in-memory-map` node), and
  `over` too; with keys sorted earlier in the query it runs a `sorted-group-by` on each part of the
  rows. A `select` runs as one `columnar-function` over the whole column. The results are the same
  in both engines, and the result is named after its input.
]

== Transforms

`apply_interp`, `apply_butterworth` and `apply_fft` are the transforms: each turns a list of a row
into another list of that row. A signal is one thing, so they share one rule, which
`transform.rs` writes once. It reads each row's values in place, as f64: the values of a Float64
List are not copied, and a Float32 column is cast once per call. Each transform calls it with what
it does to a row:

#snip("../polaroid_utils/src/transform.rs", item("transform", body: false))

- *Missing data nulls the row:* a null row, or a null value anywhere in a row of any input, gives
  a null row, since a signal with a sample missing cannot be transformed. Nothing is dropped, so
  no value moves against the values beside it.
  #example("utils/transform.rs", "a_null_row_or_a_null_value_makes_a_null_row_in_every_transform_and_every_input")
- *Invalid values flow on:* NaN and infinity are floats, so they go through the arithmetic and
  show in the output, never as a null. One NaN makes every bin of a spectrum NaN.
  #example("utils/transform.rs", "nan_and_infinity_flow_through_a_transform_into_its_output_and_never_null_it")
- *A wrong shape is refused,* since it is a mistake in the data's layout, not missing data. An
  empty list is the shortest wrong shape, and is refused with the transform's name, but for
  `xp`, where no points is a fair question with an empty answer. The texts end in "pre-filter
  with list.len() to drop such rows": a filter on the length of the lists before the transform
  keeps such rows from it.
  #example("utils/transform.rs", "an_empty_list_is_refused_with_the_name_of_the_transform")
- *A Float32 input gives Float32,* computed in f64 and rounded once at the end.
  #example("utils/transform/containers.rs", "a_float32_input_gives_float32_computed_in_f64_and_rounded_once")
- *An Array gives what the same List gives, in an Array,* of the width the output has: the same
  width for `apply_butterworth`, the width of `xp` for `apply_interp`, and `w/2 + 1` for
  `apply_fft`.
  #example("utils/transform/containers.rs", "an_array_gives_what_the_same_list_gives_in_an_array_as_wide_as_the_output")

== `apply_interp`

`apply_interp` reads `y` over `x` off at the points `xp`, per row, as numpy's `interp` does for an
`x` that rises: it draws straight lines between the points `(x, y)`, and past either end of `x` it
gives the `y` of that end. Its one kwarg is `strict`, which the Python function sends as true
unless told otherwise.

#snip("../polaroid_utils/src/apply_interp.rs", item("ApplyInterp"))

- *`y` is read off linearly at each point, and outside `x` it is the `y` of the nearer end.*
  #example("utils/apply_interp.rs", "apply_interp_reads_y_linearly_at_each_point_and_holds_the_end_values_outside_x")
- *An empty `xp` gives an empty list, but an empty `x` or `y` is refused,* since then there is
  nothing to read from. An `x` and a `y` of two lengths are refused with both lengths.
- *Under `strict`, an `x` that goes down is refused,* with the pair, as "apply_interp: x_column
  must be non-decreasing with strict=true, found 2 followed by 0", and no row number. Equal
  values pass.
  #example("utils/apply_interp.rs", "under_strict_an_x_that_goes_down_is_refused_with_the_pair_and_no_row")
- *Without `strict`, an unsorted `x` gives a wrong value without a word.*
  #example("utils/apply_interp.rs", "without_strict_an_unsorted_x_gives_a_wrong_value_without_a_word")
- *Where `x` is unsorted, repeats a value or is infinite, the result is the interp crate's, not
  numpy's,* as in 2.0.0, which used the same crate. A point on a repeated `x` reads the first `y`
  of it, where numpy reads the last:

  #{
    set text(size: 9pt)
    table(
      columns: 5,
      stroke: (x, y) => if y == 0 { (bottom: 0.6pt + faint) } else { none },
      inset: (x: 5pt, y: 3pt),
      table.header([`x`], [`y`], [`xp`], [`apply_interp`], [numpy]),
      [`[2, 0, 1]`], [`[20, 0, 10]`], [`[0.5, 1.5]`], [`[20, 20]`], [`[20, 10]`],
      [`[0, 1, 1, 2]`], [`[0, 10, 20, 30]`], [`[1]`], [`[10]`], [`[20]`],
      [`[0, 0]`], [`[1, 2]`], [`[0]`], [`[1]`], [`[2]`],
      [`[-inf, 0, inf]`], [`[1, 2, 3]`], [`[-1, 0]`], [`[NaN, NaN]`], [`[2, 2]`],
    )
  }

  Elsewhere the two can differ in the last bit: the crate reads a point off as a slope times `xp`
  plus an intercept, so at 0.3 of `x = [0, 0.1, 0.3, 0.7]` and `y = [1.1, 2.3, 0.7, 5.9]` it
  gives 0.6999999999999997, where numpy gives `y` exactly, 0.7.
- *NaN in `x` flows into the output, and `strict` passes over it,* but compares each value with the
  last one before it that is not NaN, so a NaN cannot hide a step down.
- *The output has the container of `xp` and the float dtype of `y`:* one value per point, and the
  values are those of `y`.
  #example("utils/apply_interp/dtypes.rs", "the_output_has_the_container_of_xp_and_the_inner_dtype_of_y")

== `apply_butterworth`

`apply_butterworth` filters each row with a Butterworth filter, forward and then back, as MATLAB's
`filtfilt` does: no phase lag, the magnitude response squared, and the cutoff at -6 dB. Each row
is filtered on its own, from a fresh state, so a row's result does not depend on the rows before
it. Its kwargs:

- `sample_rate`: the rate the signal was sampled at, in Hz; it must be above 0.
- `min_freq`: the cutoff of a highpass, in Hz.
- `max_freq`: the cutoff of a lowpass, in Hz. With `min_freq` it makes a bandpass, whose order is
  doubled, as in scipy's `butter`. With neither, the signal passes through as it came, and the
  rule of the transforms still holds.
- `filter_order`: the order, 4 if not given; it must be at least 1.

#snip("../polaroid_utils/src/apply_butterworth.rs", item("ApplyButterworth"))

- *A lowpass keeps a low tone and takes out a high one,* and a constant passes it as it is. *A
  highpass takes out a constant and keeps a tone well above its cutoff.*
  #example("utils/apply_butterworth.rs", "a_lowpass_keeps_a_low_tone_and_removes_a_high_one")
- *A cutoff must lie between 0 and half the sample rate,* and the two of a band must be in order.
  As in 2.0.0, these are checked when the query runs, not when it is planned:
  "apply_butterworth: max_freq must be in (0, sample_rate/2 = 100), got 100".
- *A row no longer than the padding is refused.* The filter pads each end of a row with 3 times
  its order of samples, reflected about the end sample, so a row needs one sample more; a band
  doubles it. scipy's `filtfilt` pads 3 samples more, so the values near the ends differ a little
  from scipy's. An Array narrower than that is refused at plan time, as are a `sample_rate` not
  above 0 and a `filter_order` of 0.
  #example("utils/apply_butterworth/refusals.rs", "a_row_no_longer_than_the_padding_is_refused_and_a_band_doubles_the_padding")
- *The filter is designed at the first row long enough for it,* so an order too large for every
  row is refused by the rows, and a frame of no rows passes. The design takes time that grows with
  the square of the order, so a large order over rows long enough for it is slow, as in 2.0.0.
  #example("utils/apply_butterworth/refusals.rs", "an_order_too_large_for_every_row_is_refused_by_the_rows_and_a_frame_of_no_rows_passes")

== `apply_fft`

`apply_fft` takes the one-sided FFT of each row: of $N$ samples it gives $N/2 + 1$ bins, from DC to
Nyquist, so bin $i$ is the frequency $i dot "sample_rate" / N$. $N$ must be a power of two of at
least 2. Its kwargs:

- `sample_rate`: the rate the signal was sampled at, in Hz; it must be above 0, which is checked
  when the query runs, as in 2.0.0. Only `density` uses it.
- `window`: applied to the signal first, in its periodic form, as scipy's `periodogram` does:
  `hanning` (also read as `hann`) or `blackman`. No window if not given.
- `scaling`: what a bin says, in scipy's names, for a tone of amplitude $A$ in its bin.
  `amplitude` reads $A$; `amplitude_squared` reads $A^2$; `spectrum` reads its mean square,
  $A^2 / 2$; `density` is the spectrum over the noise bandwidth of the window, in unit²/Hz, and
  without a window its sum times the width of a bin is the mean square of the signal. Not given,
  a bin is the plain magnitude of the FFT. Every bin but DC and Nyquist is doubled for the
  frequencies left out, in each scaling's own terms, so `spectrum` is half of `amplitude_squared`
  everywhere but at those two bins. The names `power` and `psd` of earlier releases are refused.

#snip("../polaroid_utils/src/apply_fft.rs", item("ApplyFft"))

- *`amplitude` reads a tone's peak amplitude in its bin,* under either window.
  #example("utils/apply_fft.rs", "the_amplitude_scaling_reads_a_tones_peak_amplitude_in_its_bin_under_either_window")
- *Without a window, `density` summed over the bins, times the width of a bin, is the mean square
  of the signal,* as Parseval has it.
- *A length that is not a power of two of at least 2 is refused,* in a row when it runs, and for
  an Array at plan time.
  #example("utils/apply_fft/shapes.rs", "a_signal_whose_length_is_not_a_power_of_two_of_at_least_2_is_refused")

== `zip_binary` and `cum_agg_runs`

`zip_binary` and `cum_agg_runs` are neither aggregations nor transforms. Each works inside a row,
element by element, as Polars works along a column: `zip_binary` applies one of Polars' binary
operators to each pair of elements, and `cum_agg_runs` gives at each position the crate's
statistic of its run so far, which for `sum`, `min`, `max` and `count` is what Polars' cumulative
functions give, but for the sign of a tied zero. So their rule for missing and invalid data is
Polars' own, not that of the transforms:

- *A null element is null in its place,* and nothing moves: a list keeps its length. `and`, `or`
  and `count` are the exceptions, as in Polars, and in `cum_agg_runs` every position whose gate is
  not true, a null gate's included, gets `outside`.
- *A null row on either side gives a null row, and empty lists give an empty list.*
- *Two lists of one row must be as long as each other,* and are refused with both lengths and no
  row number, as "zip_binary: a row's left and right lists differ in length (1 vs 2)".
- *NaN is a float:* it flows through the arithmetic, and is compared and aggregated as Polars and
  the statistics above have it.
- *Float32 is computed in f64 and rounded once,* which for these operators and for a running sum
  gives the same Float32 values as Polars.

== `zip_binary`

`zip_binary` pairs the elements of two list columns and applies an operator to each pair. Its one
kwarg, `op`, names the operator: `add`, `sub`, `mul` and `div` of floats; `and` and `or` of
Booleans; and the comparisons `gt`, `ge`, `lt`, `le`, `eq` and `ne` of floats. The kernel applies
Polars' own operator to the two lists of a row, where 2.0.0 wrote each operator out.

#snip("../polaroid_utils/src/zip_binary.rs", item("Op"), item("ZipBinary"))

- *Each operator gives per element what 2.0.0's rule gives,* null for a null element. `1 / 0` is
  infinity and `0 / 0` NaN, and a comparison follows Polars' order of floats: NaN equals NaN and
  is above every other value, and -0.0 equals 0.0. The test holds the kernel to these rows,
  written out by hand, and to Polars' operators on the same pairs, in Float32 and Float64, so a
  Polars that changed one of these rules would fail it.
  #snip("utils/zip_binary.rs", item("LEFT"), item("RIGHT"), item("ROWS"))
- *`and` and `or` follow Kleene's logic, as Polars does:* false and null is false, true or null is
  true, and otherwise a null makes a null.
  #example("utils/zip_binary.rs", "and_and_or_follow_kleene_logic_as_polars_does")
- *Arithmetic gives Float32 only if both operands are Float32,* and Float64 otherwise, as Polars'
  supertype; a comparison, `and` and `or` give Booleans. Integers are refused at plan time, so are
  Booleans for any operator but `and` and `or`, and floats for those two: "zip_binary:
  left_column must have a Boolean inner dtype for 'and'/'or', got list[f64]".
  #example("utils/zip_binary/dtypes.rs", "a_comparison_gives_booleans_and_arithmetic_is_float32_only_if_both_operands_are")
- *Two Arrays give an Array, and an Array beside a List gives a List,* since both are operands.
  #example("utils/zip_binary/dtypes.rs", "two_arrays_give_an_array_and_an_array_beside_a_list_gives_a_list")
- *A literal on either side is broadcast over the rows,* and the operands keep their order.

== `cum_agg_runs`

`cum_agg_runs` scans each row of a value column with a row of Booleans, the gate. A run is a
stretch of one gate value. True, false and null are three values, so a null gate ends a run as a
false one does. At each position of a run of true gates, the result is the aggregation of the
run's values so far, and every other position gets the value `outside`. Its kwargs:

- `aggregation`: one of the eight statistics, of a run's values so far.
- `outside`: `null` or `zero`, the value of a position whose gate is not true. The Python function
  sends `null` unless told otherwise.

#snip("../polaroid_utils/src/cum_agg_runs.rs", item("Outside"), item("CumAggRuns"))

- *Each position of a run is the aggregation of the run's values so far,* as
  `Aggregation::apply` computes it over them, so every rule of the statistics holds: NaN poisons
  `sum`, `mean` and `std` for the rest of its run, and `std` is null until a run has two values.
  The test runs every aggregation over 23 value lists, each under up to eight gates, against that
  rule.
  #example("utils/cum_agg_runs/oracle.rs", "every_position_is_the_aggregation_of_its_run_so_far_for_every_pattern_and_aggregation")
- *A run starts over after any gate that is not true,* so a NaN poisons no later run.
  #example("utils/cum_agg_runs.rs", "a_nan_poisons_the_sum_and_mean_of_its_run_and_the_next_run_starts_clean")
- *A null value adds nothing to its run and is null, but `count` gives the count so far,* as
  Polars' `cum_count` does.
  #example("utils/cum_agg_runs.rs", "a_null_value_adds_nothing_and_is_null_but_count_gives_the_count_so_far")
- *With every gate true, `sum`, `min`, `max` and `count` give what Polars' `cum_sum`, `cum_min`,
  `cum_max` and `cum_count` give,* a leading NaN or infinity too, but for the sign of a tied zero,
  below. The sum adds each value in turn from +0.0, as `cum_sum` does, so a Float32 sum that
  passes the largest Float32 on the way and comes back is finite again, in both.
  #example("utils/cum_agg_runs/cumulative.rs", "with_every_gate_true_sum_min_max_and_count_give_what_polars_cumulative_functions_give")
- *Of equal values, `min`, `max` and `median` keep the first,* as the statistics do, where Polars'
  `cum_min` and `cum_max` keep the last. Only the sign of a zero shows it.
  #example("utils/cum_agg_runs/cumulative.rs", "of_equal_values_min_max_and_median_keep_the_first_where_polars_keeps_the_last")
- *The output has the container of the values, whatever the gate,* since the gate is a mask and
  not an operand.
  #example("utils/cum_agg_runs/dtypes.rs", "the_output_has_the_container_of_the_values_whatever_the_gate_and_gives_what_a_list_gives")

A run keeps its count, sum, least and greatest value so far, and its values when `std` or
`median` needs them, sorted for `median`. The median is the statistics' `middle` of those sorted
values, so `cum_agg_runs` and the other kernels share one median. *`median` and `std` take time
that grows with the square of a run's length,* as in 2.0.0: each value is inserted into the
sorted values, and `std` takes its two passes over the whole run at each position. Over one run
of 100,000 values, in the dev profile, `median` takes about a quarter of a second and `std` about
six seconds, as 2.0.0's own steps do; every other aggregation takes about a millisecond.

== Where the crate differs from 2.0.0

Everything not listed here is 2.0.0's behaviour, its texts word for word. A Python user can meet
these differences:

- *`agg_lists` is one kernel over the crate's statistics,* where 2.0.0 built it in Python from one
  Polars aggregation per position. So an Array gives an Array, a Float32 sum is computed in f64
  and rounded once, and:
  - a sum or a mean adds in order with no compensation, where Polars compensates its rounding, so
    the rows `[1e16]`, `[1]`, `[1]`, `[-1e16]` sum to 0, where Polars gives 2;
  - a sum or a mean of a lone -0.0 is +0.0, where Polars keeps -0.0;
  - `std` takes two passes, so ten rows of `[0.1]` have a `std` of about $1.5 dot 10^(-17)$,
    where Polars gives 0;
  - of equal values `min` and `max` keep the first, where Polars keeps the last.
  #example("utils/agg_lists/arithmetic.rs", "a_sum_and_a_mean_add_the_values_in_order_so_1e16_1_1_and_minus_1e16_sum_to_zero")
- *A `filter_order` too large for the memory,* such as `2**40`, ended the process in 2.0.0, which
  designed the filter before any row. The kernel designs it at the first row long enough for it,
  so each row is refused with the padding text, and a frame of no rows passes.
- *A `count` of `cum_agg_runs` past 4 294 967 295,* which takes a row of more values than that, is
  null, where 2.0.0 gave 4 294 967 295: the count is a float cast to UInt32, as in the
  aggregations.
- *A kwarg the kernel does not know is refused,* naming it, where 2.0.0 passed it over: a typo
  such as `filter_ordr` ran with the default order in 2.0.0. The wrapper of polars-list-utils sends
  only keys the kernels know.
  #example("utils/plugin/refusals.rs", "a_misspelt_kwarg_is_refused_at_plan_time_naming_it_instead_of_being_passed_over")
- *The sign of the NaN that NaN + (-NaN) and NaN × (-NaN) give in `zip_binary`* is the one
  Polars' operator gives, the right operand's in this build. IEEE leaves the sign open, and
  2.0.0's depended on how its loop was compiled.

Only a caller from Rust meets the rest:

- *A kernel given the wrong number of inputs says so,* as "agg_slices expects exactly 2 inputs,
  got 1", where 2.0.0 panicked; `zip_binary` and `cum_agg_runs` had this text already.
- *A `list_length` of 0 is refused by the kernel,* as "agg_lists: list_length must be at least 1,
  got 0". The Python function refuses it first, as "list_length must be at least 1, got 0".
- *`call` checks the dtypes again, with the texts of plan time,* where 2.0.0's `call` gave other
  texts. Passed straight to `call`, an index column of integers is named
  "agg_slices: index_column", where 2.0.0 said "input"; two Arrays of `agg_slices` of different
  widths, and an FFT Array of width 6, get the text of plan time, where 2.0.0 gave the text of a
  row; and an operand of `and` that is not Boolean gets "zip_binary: left_column must have a
  Boolean inner dtype for 'and'/'or', got list[f64]", where 2.0.0 left out "for 'and'/'or'".
  Through Polars, `field` refuses all of these first, in both.
- *`strict` of `apply_interp` must be given.* 2.0.0's Rust side took a missing one as false, where
  the Python function's default is true; the Python function always sends it.
- *The FFT plans are kept for one call of the kernel,* where 2.0.0 kept them for a thread.
