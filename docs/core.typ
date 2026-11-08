#import "figures.typ": *

= The core <core>

The core is one pure function. `check(document, registry)` takes a pipeline file and the blocks
it may use, and returns a `Pipeline`: a Polars plan for each frame, and a fault for each thing
that is wrong.

- *`check` is total.* Every document gives a `Pipeline`, and anything wrong in it is a fault in
  the pipeline. `check` never panics, and the same input always gives the same result.
- *The core is only that function.* It has no process, thread, lock, cache, clock, logging or
  interface words. The only files it touches itself are the documents it loads and saves.
  Polars reads the data lazily, when a plan is collected.
- *What a caller builds on top stays out.* The editor's forms and its edits of a document,
  sessions, a child process, memory and drawing are not in the core. The built-in blocks are a
  crate of their own, which uses only the core's public surface.

The modules form one line. Each uses only the ones above it, so you can read each one knowing
only those before it.

```
id                NodeId, FrameId, Name, and the rules of an id
fault             Fault, Stage, Refusal, Pointer; a panic as a fault
document          Document, Node, Group: the file, field for field; load, save
schema            walking a JSON schema; Polars' own schema of an expression
names             what {"$expr": ..}, {"$value": ..} and {"$arg": ..} mean, and where they go
block             Block, Input; Sink, Target; Write
registry          Registry, Entry; one erased type for every block, and its schema
check             check(): unfold, graph, read, plan, targets
pipeline          Pipeline: what a caller may ask of it
run               collect the plans and perform the writes
```

Each rule below is held by a test in `docs/core`, named after the rule. Beside some rules the
handbook shows the test that explains it, cut down to the lines that matter.

== Ids

- *A node and a frame have different names.* A node is `split`. A frame is one output of a node:
  `split/train`. A wire and an output of the file name a frame, and a fault names a node.
- *A frame is always written in full,* also for a node with one output: `filter/frame`. So giving
  a block a second output changes no existing wire. A text without a `/` is not a frame, and is
  refused with "a frame is written `node/output`, not `split`".
  #example("core/id.rs", "a_frame_without_a_slash_is_refused")
- *A frame is split at its last `/`.* `left/keep/frame` is the node `left/keep` and the output
  `frame`. So no output of a block has a `/`, and the node of a frame may be a path.
  #example("core/id.rs", "a_frame_is_split_at_its_last_slash_and_written_back_as_it_was")
- *An id with a `/` is a path:* the id of a node inside a use of a group. The use `left` and the
  node `keep` join into `left/keep`.
  #example("core/id.rs", "a_node_inside_a_use_is_named_by_the_path_of_both")
- *An id is refused when it is empty, has a `/`, or is repeated in its list.* Two nodes with one
  id could never be told apart, and an id with a `/` would read as a path. The reason names the
  first id in the list that is refused.
- *A name is refused when it is empty or repeated.* Expressions, values and groups share one set
  of names, so `is_long` cannot be both an expression and a group. A name may have a `/`.
  #example("core/id.rs", "a_name_is_refused_when_it_is_empty_or_repeated_and_may_have_a_slash")
- *An id or a name promises nothing.* Any text can be put in one. The refusals are reasons, and
  `check` makes them faults of the file.
- *`NodeId`, `FrameId` and `Name` are separate types,* so one cannot be passed for another. In a
  file each is plain text.

== Faults

- *A fault is data.* It has the stage that found it, the node it is about, the arg of that node
  as a JSON pointer, the row of the node's frame, and the reason. Only the stage and the reason
  are always there.
- *The stage says which step found the fault, and so what the caller can do about it.*

#{
  set par(justify: false)
  table(
    columns: (auto, 1fr),
    stroke: none,
    inset: (x: 6pt, y: 4pt),
    [`File`], [the document as a whole: JSON that does not read, an id or a name that is refused.
      It names no node],
    [`Graph`], [a wire of one node that names nothing, or a node on a loop],
    [`Args`], [the args of one node: an unknown block, args that do not read, a name or a hole,
      a refusal of `valid`, a target],
    [`Plan`], [a refusal of `plan` or `sink`],
    [`Columns`], [Polars cannot tell the columns of a plan],
    [`Run`], [a collect or a write that fails],
    [`Panic`], [a panic in a block or in Polars, caught],
  )
}

- *A refusal is what a block returns.* It knows its args but not its node.
  `Refusal::at(pointer, why)` is about one arg, and `Refusal::of(why)` about none. `?` on a
  Polars error gives a refusal about no single arg, with Polars' message as the reason.
  #example("core/fault.rs", "a_refusal_is_about_one_arg_or_about_none")
- *The core turns a refusal into a fault* by adding the stage it was refused in, and later the
  node. The block knows neither.
  #example("core/fault.rs", "a_refusal_becomes_a_fault_of_its_stage_and_keeps_its_arg_and_row")
- *`row` is the row of the node's own frame that was refused,* counted from 0. A `write` sets it
  in its refusal. No other refusal or fault has one.
- *A `Pointer` is a JSON pointer,* as RFC 6901 writes it. `""` is the args as a whole, and a row
  of a list is named by its number: `/predicates/0`. A `/` in a key is written `~1`, and a `~` is
  written `~0`. A key added to a pointer is read back unchanged.
- *A fault prints as one line:* its node, its arg and its row, then its reason, as in
  `left/keep, at /n, row 3: refused`. The stage is not printed. A fault about nothing prints just
  its reason.
  #example("core/fault.rs", "a_fault_prints_its_node_arg_and_row_then_its_reason")
- *A fault is written as JSON and read back unchanged.* Each field is plain, and the stage is its
  name.
- *A panic in block code or in Polars becomes a fault at stage `Panic`,* with the panic's message
  as the reason. `caught` makes it, and like a refusal it names no node until the caller adds
  one.
  #example("core/fault.rs", "a_panic_is_caught_as_a_fault_that_names_no_node")
- `Fault::new` makes a fault about no node, arg or row: a fault of the whole file, or a caller's
  own.

== The document

A pipeline is one JSON file, and `Document` is that file, field for field.

```json
{
  "polars": "0.55.2",
  "nodes": [
    { "id": "trips", "block": "scan_parquet", "args": { "path": "trips.parquet" },
      "ui": { "x": 240, "y": 80 } },
    { "id": "left", "block": "export", "inputs": ["trips/frame", null], "args": {},
      "with": { "keep": { "$expr": "is_long" } } }
  ],
  "outputs": ["left/written"],
  "expressions": { "is_long": { "Column": "long" } },
  "values": { "top": 10 },
  "groups": { "export": { "nodes": [
    { "id": "rows", "block": "input", "args": {} },
    { "id": "keep", "block": "filter", "inputs": ["rows/frame"],
      "args": { "predicates": [{ "$arg": "keep" }] } },
    { "id": "written", "block": "output", "inputs": ["keep/frame"], "args": {} }
  ] } },
  "ui": { "tags": { "is_long": ["trips"] } }
}
```

#{
  set par(justify: false)
  table(
    columns: (auto, 2fr, 1fr),
    stroke: none,
    inset: (x: 6pt, y: 4pt),
    table.header[*Field*][*Has*][*Left out*],
    [`polars`], [the version of Polars the file is for], [never],
    [`nodes`], [a list of nodes], [never. It may be empty],
    [`outputs`], [the frames a whole Run returns, each as `node/output`], [never. It may be
      empty],
    [`expressions`], [expressions by name, each as Polars writes an expression in JSON], [when
      there are none],
    [`values`], [plain JSON by name], [when there are none],
    [`groups`], [groups by name: each is a `nodes` list and nothing else], [when there are none],
    [`ui`], [anything. The core carries it and never reads it], [when it is null],
    table.cell(colspan: 3)[*A node*],
    [`id`], [its name in its list], [never],
    [`block`], [the name of a block of the registry, or of a group], [never],
    [`inputs`], [for each input, the frame it reads as `node/output`, or `null` where it is not
      wired], [when it is empty],
    [`args`], [what the block is given], [read as `{}`. Always written],
    [`with`], [what each hole of the node is given, by the name of the hole], [when it is empty],
    [`ui`], [anything, as above], [when it is null],
  )
}

- *A document promises nothing until it is checked.* Its fields are public and anything can be
  put in them. Loading a file fills the fields and does nothing more: every other rule of the file
  belongs to `check`.
- *A field that is never left out must be there:* `polars`, `nodes` and `outputs` in the file,
  `id` and `block` in a node. A file without one is refused with "missing field `outputs`".
- *Empty fields are left out when the file is written,* but `args` is always written. A node
  without args is read as having `{}`, and is written with `"args": {}`.
  #example("core/document.rs", "what_is_empty_is_left_out_when_saved_and_args_are_always_written")
- *An input that is not wired is `null`,* and reads as `None`. Every other input is a frame,
  written in full. A bare id, as older files had it, or an empty text is refused with "a frame is
  written `node/output`, not `a`".
  #example("core/document.rs", "an_input_that_is_not_wired_is_null_and_a_node_without_args_has_empty_args")
- *Every list and map keeps its order,* including `expressions`, `values`, `groups` and `with`.
  So a file is written back as it was read.
- *An expression is stored as Polars writes it.* The core has no format of its own for
  expressions. It adds the references of the names and nothing else.
- *`ui` belongs to the caller.* The editor keeps the place of each card there, and the tags of
  names. The core carries it, in the file and in each node, whatever it has, and never reads it.
  A Run does not depend on it.
- *A group is a list of nodes kept under a name,* used as one node by a node whose `block` is that
  name.
- *Expressions, values and groups share one set of names.*

=== Loading and saving

- *`load` reads the file at a path.* Anything it cannot read is a fault at stage `File` that names
  no node. Its reason gives the path, the line and the column, then the problem:
  ```
  plant.json, line 4, column 39: unknown field `inptus`, expected one of `id`, `block`, …
  ```
  #example("core/document.rs", "json_that_does_not_read_is_refused_with_the_path_the_line_and_the_column")
- *`load` refuses*
  - JSON that does not read, a missing field, and a field of the wrong kind;
  - *an unknown field,* in the file, in a node and in a group, so that a typo is not read as
    nothing;
  - *a frame without its output,* wherever a frame is expected;
  - *a key repeated in one object,* at any depth and in `ui` too, with "the key `far` is there
    twice". JSON would let the last one win, and nothing is merged. Only `load` can see this,
    because it alone reads the text: a `Value` has each key once.
- *A file for another version of Polars is read as it is.* `check` refuses it as a whole, with a
  fault at stage `File`: "the file is for Polars 0.20.0, and this is Polars 0.55.2". No file is
  converted.
  #example("core/document.rs", "a_file_of_another_version_of_polars_is_read_as_it_is")
- *A file that cannot be read or written is a fault of the file:* its path, then the reason the
  system gave.
- *`save` writes the document as JSON,* indented by two spaces and ending in a newline.
- *Saving does not check.* A document that `check` would refuse is saved as it is, so no work is
  lost to a fault.
- *The file is written in place.* Nothing is written beside it and renamed over it. A save that
  stops part way leaves the file cut short, like any write that is cut off.

== Schemas

The args of a block have a JSON schema, and so does Polars' expression. The core reads a schema
for two things: the kind of thing a place in the args takes, and the schema a hole takes from the
place it is in.

- *A schema is walked one key at a time,* like a JSON pointer. `step` takes one key and `field` a
  whole pointer. A key is first the name of a variant of an enum; otherwise it is a property of
  an object, an entry of a map, or the number of an item in a list. A pointer that leads nowhere
  has no schema.
  #example("core/schema.rs", "a_key_is_a_variant_a_property_or_an_item")
- *A `$ref` is followed into one set of `$defs`,* and a nullable is read as what it is when it is
  not null. The schema at the end of the walk is returned as it is written, so it keeps what is
  beside its `$ref`, such as a `minimum`.
- *Polars' own schema of an expression is in its defs as `Expr`,* and `expr_defs()` returns them.
- *A place takes one of five kinds:* an expression where its schema is a `$ref` to `Expr`, text,
  a number, true or false, or anything. A list, an object and a schema that says nothing take
  anything.

== Names

A file can give an expression or a value a name, and use the name in the args of any node.
`resolve` returns a node's args with every name resolved, ready to be read into the block's type,
so a block never sees a name. The module `names` is public, so that other crates can use it:

#snip(
  "../polaroid_core/src/names/resolve.rs",
  item("resolve", body: false),
  item("given", body: false),
  item("holes", body: false),
)

The tests of this section share a few helpers in `docs/core/names.rs`. They write expressions as
Polars writes them, give a few blocks a schema as a registry would, and give the names of a shop.

=== How a name is written

A reference is a JSON object with one of three keys. It can be put wherever the thing it names
could be.

#{
  set par(justify: false)
  table(
    columns: (auto, auto, 1fr),
    stroke: none,
    inset: (x: 6pt, y: 4pt),
    table.header[*It names*][*Written*][*May also have*],
    [an expression], [`{"$expr": "is_long"}`], [`with`: what a function's holes are given],
    [a value], [`{"$value": "far"}`], [`at`: a part of it. `part`: its keys or its values],
    [a hole], [`{"$arg": "x"}`], [`at`: a part of what is given],
  )
}

- *`at` is a JSON pointer* into the value: `{"$value": "bands", "at": "/cheap/hi"}` is `10`. A
  row of a list is named by its number, `"/0"`, and a `/` in a key is written `~1`. A pointer is
  empty or starts with `/`. With any other text, such as `"1"`, the object is no reference.
- *`part` is `"keys"` or `"values"` of an object,* each as a list.
- *An object with one of the three keys and a field its kind does not take is no reference,* and
  neither is one whose name is not text or whose `with` is not an object. Such an object is not
  read as plain JSON: it is refused, wherever it is.
- *Where an expression is taken, a value is written under a literal:*
  `{"Literal": {"$value": "far"}}`. Where plain JSON is taken, such as the `n` of `limit`, it is
  written bare.
- *A reference reads as text:* `@bands.cheap.hi`, `@ladder[0]`, `@bands.keys`, and `$x` for a
  hole. A call reads as the name it calls. Reasons use this text, and the file has the object.
  #example("core/names/reference.rs", "a_reference_reads_as_text_by_its_name_and_the_part_it_reads")

=== How a name resolves

+ *The args are walked from the outside in,* and each reference is resolved where it is.
+ *A name is looked up by its kind:* `$expr` in `expressions`, `$value` in `values`.
+ *What it names is resolved in turn,* all the way down. Expressions and values may both name
  expressions and values. Only an expression has holes.
+ *`at` and `part` are read last,* from the value once everything in it is resolved.
+ *Then come the casts:* a value under `Literal` becomes a literal, and an expression where a
  number, a text or a flag is taken is worked out.

- *Args without a reference are returned as they are.*
- *A name is resolved once for each thing it is given,* however often it is used. A chain of
  thirty values that each read the one before twice resolves at once:
  #example("core/names/resolve.rs", "a_name_is_resolved_once_for_each_thing_it_is_given")
- *A name that leads back to itself is refused with the chain,* from the first name that comes
  round again: "`gross_total` uses `net_total`, which uses `gross_total`". Values and
  expressions can form such a ring between them.
- *A name that is not there is refused,* wherever it is named: in the args, or inside what
  another name stands for.
- *An expression with no reference left must read as a Polars expression,* or it is refused with
  "`three` is no expression: …". An expression that no node names is never read.
- *A fault of a name is at stage `Args`, names no node, and points at the arg that has the
  reference,* not into what the name stands for. The caller adds the node. Of several faults in
  one node's args, the first is returned.
  #example("core/names/resolve.rs", "a_fault_of_a_name_is_at_the_arg_that_has_it")

=== Values

- *A value is put bare where args name it,* whatever it is: a number, a text, a list of
  expressions.
- *A value is no expression, and is not worked out.* A text where a number is taken is left for
  the block to refuse, as a text written there would be.
- *A value may name values and expressions,* which are resolved before `at` and `part` read it.
  #example("core/names/values.rs", "at_and_part_are_read_last_once_the_value_is_resolved")
- *A value or a part that is not there is refused by name:* "there is no `@bands.cheap.top`". A
  key into a list is refused with "`@ladder` is a list: name a row, as `@ladder[0]`", and the keys
  or values of anything but an object with "an object alone has those".

=== Functions and calls

An expression that has a hole is a function. A reference with `with` calls it and gives each
hole.

```json
"gross_of": { "BinaryExpr": { "left": { "$arg": "x" }, "op": "Multiply",
                              "right": { "$arg": "rate" } } }
...
{ "$expr": "gross_of", "with": { "x": { "Column": "net" }, "rate": { "$expr": "rate" } } }
```

- *A call gives each hole what is put in its place.* That may be anything that could be written
  there: an expression, a part of a value as a literal, a text where a column is named.
  #example("core/names/calls.rs", "a_call_gives_each_hole_of_a_function_what_is_put_in_its_place")
- *What a call gives is resolved where the call is,* so a call may give a name, another call, or
  a hole of the function it is in. That is how a function passes its holes on.
- *Every hole is given, and nothing else.* A call that leaves a hole out is refused with
  "`gross_of` takes `rate`, which is not given", and one that gives what no hole takes with
  "`gross_of` takes no `tax`". A function named without `with` gives nothing.
- *What is given must be of the kind its hole takes:* "`rounded`: `places` is the text \"two\",
  where a number is taken". What still has a reference in it is not judged.
- *A part that the given value does not have is refused by the hole:* "there is no `$band.hi`".
- *A function that calls itself is refused with the chain,* also through what a call gives.

=== The holes of a function

- *`holes` returns the holes of a function as the JSON schema of an object:* one property for
  each hole, in the order the holes first appear, all required. An expression without holes is an
  object with no properties.
  #example("core/names/holes.rs", "the_holes_of_a_function_are_an_object_with_one_required_property_each")
- *A hole takes the schema of its place,* found by walking Polars' schema of an expression to
  that place.
- *A hole passed on in a `with` takes the schema of the hole it fills.* A hole with `at`, or one
  under `Literal`, takes anything.
- *A hole in two places takes both schemas,* as an `allOf`, and one schema twice is that schema.
  A call is judged by the first kind in the `allOf` that is not anything. The function is refused
  only when the two places take different kinds: "`$x` stands where an expression is taken, and
  where text". So is every call of it.
- *`holes` checks the function alone,* with its holes left open: every name it uses must be
  there, every call in it whole, and none may lead back to it. What is wrong is a fault at stage
  `Args` with no node.

=== What a node and a use give

A node may have a hole in its args, and so may the nodes of a group. The `with` of the node gives
it, or else the `with` of the use of the group the node is in.

```json
{ "id": "top", "block": "limit", "args": { "n": { "$arg": "s", "at": "/most" } },
  "with": { "s": { "$value": "left" } } }
```

- *The `with` of a node is checked first:* an entry that no hole of its args reads is refused
  before anything else, with no pointer, as "`out` takes no `tax`". A hole of a node does not
  reach into a function, which has its own holes.
- *What a `with` gives is resolved where it is, and each hole reads its part of it:* `top` reads
  `$s` at `/most`, and `folder` of the same value is never read. So one value can serve every
  node of a branch.
  #example("core/names/given.rs", "the_with_of_a_node_fills_its_holes_and_each_hole_reads_its_part")
- *A node takes what it gives itself before what its use gives.* A hole that neither gives is
  refused: "`$s` is not given", or "`$n` is not given by `u`" under the use `u`.
- *A hole in the `with` of a node of a group is a hole of the group,* which is how a hole is
  passed on to a use inside the group. In a node of the file it belongs to nothing, and is
  refused: "`$s`: `$x` is a hole, and stands in no function or group".
- *What a `with` gives that does not resolve is a fault at the hole that reads it,* and its reason
  starts with the hole: "`$s`: no value is called 'gone'". A hole that reads what a use gives,
  where that does not resolve, is refused with "`$n`: what `u` gives is faulty".
- *A use gives every hole of its group, and nothing else.* The holes of a group are those its
  nodes leave open and those in the `with` of its nodes, in the order each first appears. `gives`
  checks, in this order: a hole that is not given, an entry no hole takes, an entry that does not
  resolve.
  #example("core/names/uses.rs", "a_use_gives_every_hole_of_its_group_and_nothing_else")
- *An expression that a node or a use gives is worked out where a number is taken,* and the
  reason names the use that gave it: "`$n`, given by `u`, is no number, which `n` takes".

#note(kind: "Left for check")[
  Two things about the holes of a group need the registry, so `check/read` will do them: the
  schema each hole of a group takes from the args of the block it is in, and the refusal of a
  hole that is in places of different kinds across the group's nodes. The walk in
  `names/holes.rs` does this for a function, against Polars' own defs. To walk a block's args it
  will need the registry's defs as a parameter, which it does not take today.
]

=== A value where an expression is taken

- *Under `Literal`, a value becomes the Polars literal it is.* A number, a text, a flag or null is
  the literal of its kind, as Polars writes it.
- *A list of one kind is a column of that kind,* and its whole numbers are 64 bits wide. Whole
  numbers among other numbers are floats. A list of lists is a column of lists.
- *An object is one struct with its fields in their order,* all the way down: an object in it is
  a struct, and a list in it is one list value.
- *A list of mixed kinds is no literal:* "`@mixed` is no list of one kind, which a literal takes".
  *Nor is an expression:* "`@column` is an expression, which is no literal". A named expression
  under `Literal` is refused too: "`@rate` is an expression, and a literal takes a value".
- *A part of what a hole is given is a literal under a literal,* as a part of a value is.
  #example("core/names/literal.rs", "a_part_of_a_value_is_a_literal_in_an_expression")

=== An expression where a value is taken

- *Where an arg takes a number, a text or a flag and names an expression, Polars works the
  expression out* over a frame of no rows and no columns, and its one result is the value. A call
  and a field of a struct literal are worked out the same way.
  #example("core/names/cast.rs", "a_number_arg_may_name_an_expression_that_is_a_number")
- *An expression that reads a column, counts the rows or has more than one row is refused
  there,* and so is a result of another kind than the arg takes: "`gross` is no number, which
  `n` takes", "`rate` is no text, which `title` takes".
- *Only a number, a text or a flag comes out of an expression.* A list or a struct is refused as
  "`band` is no text, which `title` takes". A result of any other kind, such as a date or a
  decimal, is refused with the cast that would make it fit, and the person writes that cast in the
  expression: "`date` is a date, and `title` takes text: cast it to text".
  #example("core/names/cast.rs", "a_result_of_any_other_kind_is_refused_until_the_expression_casts_it")
- *Where a whole number is taken, a result such as `6.0` is `6`.* A result such as `6.5` is
  refused, and so is a float of $2^63$ or more: "`half` is no whole number, which `n` takes". A
  whole number above the largest `i64` is still a number where any number is taken.
- *Only an expression at a number, a text or a flag is worked out.* One at a place the schema does
  not describe, or in a list of expressions, stays an expression. An entry of a map takes an
  expression as its entries take it.
- *An object that a hole is given is worked out as if it were named there.* Anything else a hole
  is given is left as it is, as a value is, for the block to refuse.

=== What is refused

A fault of a name is a fault of the node that uses it, at stage `Args`, and its pointer is the
arg that has the reference. The test `each_row_of_the_table_is_refused_with_its_reason_at_its_arg`
in `docs/core/names/refused.rs` goes through every row.

#{
  set par(justify: false)
  table(
    columns: (1fr, 1.2fr),
    stroke: none,
    inset: (x: 6pt, y: 4pt),
    table.header[*Refused*][*The reason given*],
    [a name that is not there], [#raw("no expression is called 'rate'")],
    [a name that leads back to itself], [#raw("`gross` uses `net`, which uses `gross`")],
    [a hole that a call does not give], [#raw("`gross_of` takes `rate`, which is not given")],
    [a hole the function does not have], [#raw("`gross_of` takes no `tax`")],
    [a hole given the wrong kind], [#raw("`rounded`: `places` is the text \"two\", where a number is taken")],
    [a hole of a node that nothing gives], [#raw("`$x` is not given")],
    [a hole in two places of different kinds], [#raw("`$x` stands where an expression is taken, and where text")],
    [a part that is not there], [#raw("there is no `@bands.cheap.top`")],
    [a key into a list], [#raw("`@ladder` is a list: name a row, as `@ladder[0]`")],
    [a value that has no literal], [#raw("`@mixed` is no list of one kind, which a literal takes")],
    [an object that is half a reference], [#raw("{\"$value\":\"bands\",\"at\":1} holds `$value`, and is no reference")],
    [an expression where a whole number is taken, that is none], [#raw("`half` is no whole number, which `n` takes")],
    [an entry of a node's `with` that no hole reads], [#raw("`out` takes no `tax`")],
    [a hole in a `with` of a node of the file], [#raw("`$s`: `$x` is a hole, and stands in no function or group")],
    [what a `with` gives that does not resolve], [#raw("`$s`: no value is called 'gone'")],
  )
}
