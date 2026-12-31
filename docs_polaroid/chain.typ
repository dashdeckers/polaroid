// The chapter of chains: an expression read as its calls, written on one line, changed by a call.
#import "figures.typ": *

= Chains <chain>

An expression is Polars' own JSON, and nothing else is ever kept of it: a call that is typed is
read into that JSON at once. The crate `polaroid_chain` reads that JSON against the methods
table of the built-ins (@builtins), where every kind of node is a call as Python writes it. It
has no window and does no Polars work, so each of its rules is a test of values.

#snip("../polaroid_chain/src/lib.rs", part("pub use"))

== A chain is its calls

#snip("../polaroid_chain/src/links.rs", item("Link"), item("links", body: false))

- *A chain is its calls, from what it starts from to its last, each with its places.* A place is
  a pointer under the whole expression, so an argument of a call is a place of the file as any
  field of a form is (@edit, @form), and is drawn by the same walk from the schema the table has
  for it. The walk goes down by receivers and not by recursion, so a long chain costs no stack.
  #example("chain/links.rs", "a_chain_is_its_calls_from_what_it_starts_from_to_its_last_each_with_its_places")
- *A name, a hole or nothing that a chain starts from is no call.* It stands at the receiver of
  the first call, or is the whole expression.
  #example("chain/links.rs", "a_name_a_hole_or_nothing_that_a_chain_starts_from_is_no_call")

== One line, as Python writes it

#snip("../polaroid_chain/src/text.rs", item("text", body: false))

The text is what a closed rail, the search and a hover show. It is for reading: nothing reads it
back.

- *A chain is written from what it starts from, with each call after a dot in its namespace.* A
  function is under `pl`, or under its own namespace. An operator is the method Python has for
  it, as it is a call in the chain: `.add(2)`, `.gt(1)`, `.and_(..)`.
  #example("chain/text.rs", "a_chain_is_written_from_what_it_starts_from_with_each_call_after_a_dot_in_its_namespace")
- *A literal is its bare value as Python writes it:* `1.5`, `"hi"`, `True`, `None`.
  #example("chain/text.rs", "a_literal_is_its_bare_value_as_python_writes_it")
- *An input at its default is left off the end, and an option left out is three dots.* A call of
  no inputs shows its first option where that is plain; a named data type is `pl.String`.
  #example("chain/text.rs", "an_input_at_its_default_is_left_off_the_end_and_an_option_left_out_is_three_dots")
- *An option that is not at its default stands under its name, and as three dots where it is
  no line:* `.round(3, mode="HalfAwayFromZero")`, `.sort_by(pl.col("b"), sort_options=…)`. So
  a line says which options are set, and leaves out only those that are as Polars has them.
  #example("chain/text.rs", "an_option_that_is_not_at_its_default_stands_under_its_name_and_as_three_dots_where_it_is_no_line")
- *An input that has to be given and is not is an underscore,* as one of a kernel's that a file
  leaves out: `t.pair(pl.col("a"), _)`.
  #example("chain/text.rs", "an_input_that_has_to_be_given_and_is_not_is_an_underscore")
- *An option that has to be given and is not stands under its name,* as a kwarg that its
  kernel requires: `t.mean(pl.col("a"), n=None, …)`. A line leaves out what may be left out,
  and never what the call cannot do without.
  #example("chain/text.rs", "an_option_that_has_to_be_given_and_is_not_stands_under_its_name")
- *The arguments on a line are the inputs that are set or kept, and it says if any is left out.*
  `on_line` is the rule of what a line shows alone, for the window: a folded call shows these
  and the options that are set, and an argument a person edits on the line is kept on it. The
  first option of a call of no inputs stands without its name where the caller can draw it on the
  line, which the text and the window each answer for themselves.
  #snip("../polaroid_chain/src/text/line.rs", item("on_line", body: false))
  #example("chain/text.rs", "the_arguments_on_a_line_are_the_inputs_that_are_set_or_kept_and_it_says_if_any_is_left_out")
- *The arguments of a call are written alone, for its line,* where the window draws the
  method as a pick and what follows it as text.
  #snip("../polaroid_chain/src/text.rs", item("arguments", body: false))
  #example("chain/text.rs", "the_arguments_of_a_call_are_written_alone_for_its_line")
- *A literal is typed as its bare value, and what is typed is the literal Polars writes:* a
  number, `True`, `False` and `None` are themselves, nothing typed is `None`, as the word is,
  and all else is a text, which is in quotes only where it would read as one of those without
  them.
  #snip("../polaroid_chain/src/text/literal.rs", item("typed", body: false), item("is_bare"), item("literal_of", body: false))
  #example("chain/text.rs", "a_literal_is_typed_as_its_bare_value_and_what_is_typed_is_the_literal_polars_writes")
- *A number is read as Python writes it:* `.5`, `2.` and `1_000` are numbers, and `007` is a
  text.
  #example("chain/text.rs", "a_number_is_read_as_python_writes_it")
- *Quotes of either kind stand about a text, as Python has them.*
  #example("chain/text.rs", "quotes_of_either_kind_stand_about_a_text_as_python_has_them")
- *The tag of a variant is written as Python has it:* `pl` and a dot before a data type that
  is named outright, which the file tags `Literal`, and else the tag before round brackets.
  The window draws a variant by it (@gui-chain), and the text of a named data type is made
  of it.
  #snip("../polaroid_chain/src/text/literal.rs", item("tag"))
  #example("chain/text.rs", "the_tag_of_a_variant_is_written_as_python_has_it")
- *A name is written with its sign, and a call of one with what it gives each hole:* `@name`
  for an expression or a value, `$name` for a hole, as the core writes a reference (@core). A
  value under a literal is its name alone.
  #example("chain/text.rs", "a_name_is_written_with_its_sign_and_a_call_of_one_with_what_it_gives_each_hole")
- *Nothing is an underscore, and a node of no method is its variant in brackets.*
  #example("chain/text.rs", "nothing_is_an_underscore_and_a_node_of_no_method_is_its_variant_in_brackets")
- *A kernel is written as a function of its plugin.*
  #example("chain/text.rs", "a_kernel_is_written_as_a_function_of_its_plugin")

== A call put on, replaced, taken away

#snip(
  "../polaroid_chain/src/call.rs",
  item("called", body: false),
  item("read", body: false),
  item("removed", body: false),
  item("replaced", body: false),
)

Each returns the whole expression anew, which is one `Put` at the place of the expression
(@edit), and `read` returns nothing where what is typed is no such call. None of the others
refuses: a pointer that leads nowhere changes nothing. What the core makes of the result is the
core's to say.

- *A call is put on what stands at a place, with its arguments at Python's defaults.* What stood
  there is its receiver. A function takes none, so it stands in place of what was there.
  #example("chain/call.rs", "a_call_is_put_on_what_stands_at_a_place_with_its_arguments_at_python_s_defaults")
- *A call is read as Python writes it, with a text or a number for an argument that is one.* A
  number is of the kind the argument has by default, so `round(2.5)` is no call, and a text
  stands in double quotes, or in single ones where the brackets hold no double quote and no
  backslash. What is given for an expression, a keyword and a call in a call are not read, and
  neither is `pl.lit(3)`: a literal is typed bare.
  #example("chain/call.rs", "a_call_is_read_as_python_writes_it_with_a_text_or_a_number_for_an_argument_that_is_one")
- *A call taken away leaves what it was called on, or nothing.*
  #example("chain/call.rs", "a_call_taken_away_leaves_what_it_was_called_on_or_nothing")
- *Another call in its place is called on what the old one was, and keeps the arguments both
  take:* one of the same name and schema, but for what is said of it, stays as it was given, as the
  `other` of `gt` is that of `lt`. The rest of the old call goes with it, and the rest of the new
  one is at its defaults.
  #example("chain/call.rs", "another_call_in_its_place_is_called_on_what_the_old_one_was_and_keeps_the_arguments_both_take")
- *An argument that both calls take is kept where the new call has no place for it yet:* a function
  of a plugin is put with none of its options written, and one that was given to the old is written.
  #example("chain/call.rs", "an_argument_that_both_calls_take_is_kept_where_the_new_call_has_no_place_for_it_yet")

== The methods offered at a place

#snip("../polaroid_chain/src/fits.rs", item("ORDER"), item("fits"), item("operator", body: false))

A method is offered by what it reads as (@builtins-methods), which is what a person types to
find it.

- *The methods called on an expression are offered in the order of their groups, and then by name.*
  Its own come before those of a namespace, and texts, dates and lists before the other namespaces.
  #example("chain/fits.rs", "the_methods_called_on_an_expression_are_offered_in_the_order_of_their_groups_and_then_by_name")
- *Where nothing stands, the functions are offered under their full names:* those of Polars before
  the selectors.
  #example("chain/fits.rs", "where_nothing_stands_the_functions_are_offered_under_their_full_names")
- *An operator is the method that Polars says it is:* `>` is `gt`, and `&` is `and_`. What Polars
  says of a method names its operator, so no list of them is kept.
  #example("chain/fits.rs", "an_operator_is_the_method_that_polars_says_it_is")
