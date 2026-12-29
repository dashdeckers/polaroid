// The chapter of forms: a form as data from a schema and a value, and how a number is written.
#import "figures.typ": *

= Forms <form>

The crate `polaroid_form` is how the editor knows what to draw for a value: one walk over a
JSON Schema and the value under it gives the lines of a form as plain data. It has no window and
does no Polars work, so each of its rules is a test of values. The chapter has
the walk, several kinds, grids and pairs, a block's own marks and the data, where a fault is said,
the numbers, and where anything may stand.

#snip("../polaroid_form/src/lib.rs", part("pub use"))

== The walk

#snip("../polaroid_form/src/fields.rs", item("fields", body: false))
#snip(
  "../polaroid_form/src/field.rs",
  item("Field"),
  item("Look"),
  item("Stands"),
  item("Control"),
  item("Format"),
  item("Choice"),
)

A form is a list of fields in the order they are drawn, and nothing in it is a widget: it can be
compared, kept and tested. Each field has the pointer of its value under the form's root, so a
field is a place (@edit), and a fault of the core's at that pointer is a fault of that field. A
control with fields of its own, such as an object or a list, has them after it. The walk reads
the schema with the core's reader (@core) and decides nothing about validity: *a control offers
and never refuses.*

The walk follows the value, and not the schema. A schema that refers to itself, as Polars'
`Expr` and `DataType` do, costs only what the value holds.

- *A form is the value itself, then a field for each part,* with the label, the help and the
  default its schema gives it: the key, the doc comment of the block's field, and `default`.
  #example("form/fields.rs", "a_form_is_the_value_itself_then_a_field_for_each_part_with_its_label_help_and_default")
- *A part stands given, null, left out for its default, or missing though required.* A part
  that is not required and has no default is left out for nothing. A place that may be null
  says so, since such a place is cleared by a cross while it shows something.
  #example("form/fields.rs", "a_part_stands_given_null_left_out_for_its_default_or_missing_though_required")
- *Every argument of every built-in block is drawn from its schema alone.* No block brings a
  control, the walk knows no block, and no place of any of them is left as JSON in text.
  #example("form/fields.rs", "every_argument_of_every_built_in_block_is_drawn_from_its_schema_alone")
- *A list has a field for each item it holds; an expression is one field; a name is a name
  where no expression is taken.* An expression is drawn as its chain, which is not this crate's,
  so the walk stops there, and a name where one is taken is where that chain starts. Elsewhere a
  place that holds a reference, bare or under a literal, is a name whatever its schema takes.
  #example("form/fields.rs", "a_list_has_a_field_for_each_item_it_holds_an_expression_is_one_field_and_a_name_where_none_is")
- *A choice offers each value with its help, and a variant with fields has them once picked.*
  A choice is an `enum` or a `oneOf` of `const`s; a variant is a `oneOf` in which a case is an
  object of one required key, the tag. What a pick writes is in the choice: a tag is written
  with what each of its required fields starts from.
  #example("form/fields.rs", "a_choice_offers_each_value_with_its_help_and_a_variant_with_fields_has_them_once_picked")
- *A held value picks the choice of the same value, and a number by what it is worth,* so `5`
  picks a choice `5.0`; a tagged value picks its tag, and `Abc` is not `abc`.
  #example("form/fields.rs", "a_held_value_picks_the_choice_of_the_same_value_and_a_number_by_what_it_is_worth")
- *An object left out shows its parts with their defaults,* while what it stands in is written,
  and no deeper: what a part's default holds is drawn too and stands as left out. A part that
  may be null and is left out is one line.
  #example("form/fields.rs", "an_object_left_out_shows_its_parts_with_their_defaults_and_what_a_default_holds_is_no_ones")
- *A part of a default that is only written whole has that default with it,* as the field's
  `whole`: an item of a list, an entry of a map, and a field of an object to which its own
  schema gives no default.
  #example("form/fields.rs", "a_part_of_a_default_that_is_only_written_whole_has_that_default_with_it")
- *A map has a field for each entry, and a tuple one for each part.*
  #example("form/fields.rs", "a_map_has_a_field_for_each_entry_and_a_tuple_one_for_each_part")
- *A list of a few values is ticks, and a string says what it is for by its `format`:* `path`,
  `directory`, `color` and `lines`. Any other format is a line of text.
  #example("form/fields.rs", "a_list_of_a_few_values_is_ticks_and_a_string_says_what_it_is_for_by_its_format")
- *A new item starts from its default, else null where it may be, else the least it can hold:*
  nought or the least number its bounds allow, empty text, the first choice, an object of its
  required parts. A list and a map carry that value for their `+`.
  #example("form/fields.rs", "a_new_item_starts_from_its_default_else_null_where_it_may_be_else_the_least_it_can_hold")
- *A list, a tuple and an object that hold nothing have the least they can hold to start from,*
  as the field's `start`: what a person gives the place in one step, where nothing can be
  typed or picked.
  #example("form/fields.rs", "a_list_a_tuple_and_an_object_that_hold_nothing_have_the_least_they_can_hold_to_start_from")
- *A definition that holds itself starts as null inside itself,* so no start goes round.
  #example("form/fields.rs", "a_definition_that_holds_itself_starts_as_null_inside_itself")

== Several kinds, grids and pairs

- *A place that takes anything offers each kind, and is laid out as what it holds:* text, a
  whole number, a number, a flag, a list, a table. A named value has no schema, so its form is
  this one, and so are the rows of a `table`. A list and a table of anything hold anything again.
  `Control::held` returns the control of what the place holds, under the kinds.
  #example("form/kinds.rs", "a_place_that_takes_anything_offers_each_kind_and_is_laid_out_as_what_it_holds")
- *A place that holds nothing has no kind yet,* and a `$ref` that leads nowhere is the one
  schema drawn as JSON in text.
  #example("form/kinds.rs", "a_place_that_holds_nothing_has_no_kind_yet_and_a_schema_that_leads_nowhere_is_json")
- *An `anyOf` offers each arm, and the value held picks the arm whose fields follow.* An arm is
  offered under its `title`, else the name of its def, else the word for its type, with the
  value it starts from. The first arm that takes the value holds it. Null is no arm: it is the
  cross every place that may be null has. The core reads a place by its first arm, which is
  enough to say what kind of thing a hole takes; a form must not, since it would write a value
  of the wrong arm.
  #example("form/kinds.rs", "an_any_of_offers_each_arm_and_the_value_held_picks_the_arm_whose_fields_follow")
- *Two or more rows of the same keys and plain cells are a grid,* where the schema says
  nothing of an item. A grid has no field for a cell: the window draws the cells from the value.
  #example("form/kinds.rs", "two_or_more_rows_of_the_same_keys_and_plain_cells_are_a_grid_with_no_field_for_a_cell")
- *A schema in several parts is drawn by its first.* A hole that stands in two places has both
  schemas as an `allOf`; the core judges the rest.
  #example("form/kinds.rs", "a_schema_in_several_parts_is_drawn_by_its_first")
- *Two numbers alike with both bounds are a pair on one slider,* with no field for a part.
  #example("form/pair.rs", "two_numbers_alike_with_both_bounds_are_a_pair_on_one_slider_with_no_field_for_a_part")
- *Two parts that allow the same few numbers are a pair that stops only at those.*
  #example("form/pair.rs", "two_parts_that_allow_the_same_few_numbers_are_a_pair_that_stops_only_at_those")

== A block's own marks, and the data

#snip("../polaroid_form/src/hint.rs", item("Facts"))

A block shapes its form in its schema and nowhere else: by the standard keywords the walk reads
above, and by one keyword of polaroid's own, `x-form`, written beside the field it is about. A
kernel's options and a group's holes are schemas too, so they are shaped the same way. No block
brings a control, and nothing here knows a block.

Some marks ask about the data: which columns an input has, what a column holds. The walk is told
that as `Facts`, and decides nothing by itself: the columns come from a check, the values and
the least and most of a column from a small query of the worker beside a collect (@work). A mark
whose facts are not known yet changes nothing.

- *Until the data is known, every mark leaves the control its schema gives:* a column is typed,
  a pick of values is a list, bounds from the data are none. A mark that points at a field that
  picks no column is passed over, as inside a group's hole, where that other field is not.
  #example("form/hints.rs", "until_the_data_is_known_every_mark_leaves_the_control_its_schema_gives")
- *A column is picked among those of its input,* with `"column": {"of": "left"}`. Each is
  offered with its type as its help. With a `kind` (`number`, `text`, `time`, `flag`, `list`) a
  column of another kind is greyed, and with `apart` so is a column that another field of the
  same mark holds, among the fields at the top of the form. A list of columns is ticks.
  #example("form/hints.rs", "a_column_is_picked_among_those_of_its_input_greyed_where_of_another_kind_or_held_apart")
- *The values of the column another field holds are a choice, or ticks on a list, once it holds
  one,* with `"values": "/column"`: a pick that hangs on an earlier pick. Until that field holds
  a column, the control is `Waits` with the pointer of that field.
  #example("form/hints.rs", "the_values_of_the_column_another_field_holds_are_a_choice_or_ticks_once_it_holds_one")
- *The least and most of a column bound a number, and make a tuple of two a pair,* with
  `"extent": "/column"`: a slider over the data's own range, on whole steps for a whole column.
  #example("form/hints.rs", "the_least_and_most_of_a_column_bound_a_number_and_make_a_tuple_of_two_a_pair")
- *A map keyed by columns has a line for each column, and for each key it holds besides,* with
  `"keys": {"columns": "frame"}`: what `rename` wants. A key the input no longer has stays, so
  that it can be seen and taken out.
  #example("form/hints.rs", "a_map_keyed_by_columns_has_a_line_for_each_column_and_for_each_key_it_holds_besides")
- *A part its block refuses has a line only where the file holds a value there,* with
  `"refused": ["slice"]` on the object it is a part of: Polars' options have parts that a block
  takes no value for. A value a file holds there is shown, so that it can be seen and taken out.
  #example("form/hints.rs", "a_part_its_block_refuses_has_a_line_only_where_the_file_holds_a_value_there")
  #example("form/fields.rs", "the_forms_of_the_built_in_blocks_have_no_line_for_an_option_those_blocks_refuse")
- *A field says where it stands,* with `pinned`, `group`, `beside`, `span` and `note`, which the
  walk hands on as `Look`. *A mark the walk does not know is passed over,* so a block written
  for a newer editor opens in this one. Marks that do not read as marks are none.
  #example("form/hints.rs", "a_field_says_where_it_stands_and_a_mark_the_walk_does_not_know_is_passed_over")

== Where a fault is said

#snip("../polaroid_form/src/fault.rs", item("nearest", body: false))

- *A fault is said at its place, else at the nearest place drawn above it, else at the top,*
  so that none is dropped. The form's first field is the value itself, which is above every
  place.
  #example("form/fault.rs", "a_fault_is_said_at_its_place_else_at_the_nearest_place_drawn_above_it_else_at_the_top")

== Numbers

#snip("../polaroid_form/src/number.rs", item("Bound"), item("Number"))
#snip("../polaroid_form/src/number/typed.rs", item("read", body: false))
#snip(
  "../polaroid_form/src/number/handle.rs",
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

#snip("../polaroid_form/src/number/step.rs", item("stepped"))

A number is also moved where it is typed, by a notch of the wheel or of an arrow key. The
rule works on the text, not on the number, so that the field keeps the digits a person typed:
a notch is one of the last digit, and a digit that comes to nought stays.

- *A notch is one of the last digit typed, and the number keeps its digits.*
  #example("form/step.rs", "a_notch_is_one_of_the_last_digit_typed_and_the_number_keeps_its_digits")
- *The step and the bounds of a field win over the digits typed.*
  #example("form/step.rs", "the_step_and_the_bounds_of_a_field_win_over_the_digits_typed")
- *What is no number in plain digits is not moved, and a whole field takes no point.* A number
  written with an exponent is not moved either.
  #example("form/step.rs", "what_is_no_number_in_plain_digits_is_not_moved_and_a_whole_field_takes_no_point")

== Where anything may stand <form-any>

#snip("../polaroid_form/src/any.rs", item("read"), item("written"), item("kind"), item("turned"))

A named value, a socket and the rows of a `table` have no schema to say what a `3` typed
there is. The rule is JSON's, with text for all that JSON does not read, so that text needs no
quotes: digits alone are a whole number, a point or an exponent makes a float, `true` and
`false` are flags, and `03` and `abc` are text. A field is marked where its schema says nothing.

- *Where anything may stand, what is typed is what JSON reads, and else text.*
  #example("form/step.rs", "where_anything_may_stand_what_is_typed_is_what_json_reads_and_else_text")
- *A value is written as it is typed, with text in quotes only where it reads otherwise,* so
  what a field shows reads as the value it holds.
  #example("form/step.rs", "a_value_is_written_as_it_is_typed_with_text_in_quotes_only_where_it_reads_otherwise")
- *A value says what it was read as, and turns to the next thing its characters spell:* `3`,
  `3.0` and `"3"` come round, which is how a number is made text and text a number.
  #example("form/step.rs", "a_value_says_what_it_was_read_as_and_turns_to_the_next_thing_its_characters_spell")
- *A field is marked where its schema says nothing of what it holds.*
  #example("form/kinds.rs", "a_field_is_marked_where_its_schema_says_nothing_of_what_it_holds")
