// The chapter of forms: a form as data from a schema and a value, and how a number is written.
#import "figures.typ": *

= Forms <form>

The crate `polaroid_form` is how the editor knows what to draw for a value: one walk over a
JSON Schema and the value under it gives the lines of a form as plain data. It has no window and
does no Polars work, so each of its rules is a test of values. This chapter grows with the crate;
so far it has the numbers.

#snip("../polaroid_form/src/lib.rs", part("pub use"))

== Numbers

#snip(
  "../polaroid_form/src/number.rs",
  item("Bound"),
  item("Number"),
  item("read", body: false),
  item("nudged", body: false),
  item("slid", body: false),
)

A number reaches the file in three ways: a person types it, drags the handle beside it, or
slides. Each is a function of the field and nothing else, and what it returns is the number the
file gets, to the last digit. A field is whole or not, and has the bounds and the step its schema
gives it: `minimum`, `maximum`, their exclusive forms, and `multipleOf`.

- *A whole number is read to its last digit, and never through a float:*
  `18446744073709551615` is written as itself. Text that is a float too large to be exact,
  `1e20`, writes nothing in a whole field.
  #example("form/number.rs", "a_whole_number_is_read_to_its_last_digit_and_never_through_a_float")
- *A whole field reads a whole number however it is typed, and no fraction:* `6.0` and `1.` are
  `6` and `1`, `1e3` is `1000`, and `1.5` is no number of the field. A comma is not read there,
  so `1,000` is not `1`.
  #example("form/number.rs", "a_whole_field_reads_a_whole_number_however_it_is_typed_and_no_fraction")
- *A float field writes a float, and reads a comma as the point:* typed `1` is written `1.0`,
  and `1,5` is `1.5`.
  #example("form/number.rs", "a_float_field_writes_a_float_and_reads_a_comma_as_the_point")
- *Text that is no number yet writes nothing,* and `read` says why: `-`, `.`, `1.e`, `inf`,
  `NaN`, and a number too small to write, which would have become nought.
  #example("form/number.rs", "text_that_is_no_number_yet_writes_nothing")
- *A number past a bound is read all the same, and the field says the bound.* A control offers
  and never refuses: whether the number is valid is the block's to say, and the core's fault is
  shown at the field like any other.
  #example("form/number.rs", "a_number_past_a_bound_is_read_all_the_same_and_the_field_says_the_bound")
- *A handle on a whole field moves by whole numbers and writes whole numbers:* up one and back
  is `5`, not `5.0`. A number that is not whole goes to the whole number of the side it moves to.
  #example("form/number.rs", "a_handle_on_a_whole_field_moves_by_whole_numbers_and_writes_whole_numbers")
- *A handle on a float moves by a tenth of its size and writes what a person reads:* `0.95` up
  ten steps is `1.05`, `0.002` steps by `0.0001`, and nought is never written with a minus.
  #example("form/number.rs", "a_handle_on_a_float_moves_by_a_tenth_of_its_size_and_writes_what_a_person_reads")
- *A handle stops at a bound, and one step before a bound that is out.*
  #example("form/number.rs", "a_handle_stops_at_a_bound_and_one_step_before_a_bound_that_is_out")
- *A slider writes a number on its step between its bounds, and whole in a whole field:* the
  sixth step of `0.05` is `0.3`, not `0.30000000000000004`.
  #example("form/number.rs", "a_slider_writes_a_number_on_its_step_between_its_bounds_and_whole_in_a_whole_field")
