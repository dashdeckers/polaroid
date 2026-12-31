#import "figures.typ": *

= The core <core>

The core is one pure function. `check(document, registry, kernels, pipeline_directory)` takes a
pipeline file, the blocks it may use, the kernels it may call and the directory the file is in, or
none for a file with no place yet, and returns a `Pipeline`: a Polars plan for each frame, and a
fault for each thing that is wrong.

- *`check` is total.* Every document gives a `Pipeline`, and anything wrong in it is a fault in
  the pipeline. `check` never panics, and the same input always gives the same result.
- *The core is only that function.* It has no process, thread, lock, clock, logging or interface
  words, and it keeps no rows. The only files it touches itself are the documents it loads and saves.
  Polars reads the data lazily, when a plan is collected, and *a check reads no rows*: see
  "Columns" for the headers a block may read.
- *What a caller builds on top stays out.* The editor's forms and its edits of a document,
  sessions, a worker process, memory and drawing are not in the core. The built-in blocks are a
  crate of their own, which uses only the core's public surface.

The modules form one line. Each uses only the ones above it, so you can read each one knowing
only those before it.

```
id                NodeId, FrameId, Name, and the rules of an id
fault             Fault, Stage, Refusal, Pointer; a panic as a fault
document          Document, Node, Group: the file, field for field; load, save
schema            walking a JSON schema; Polars' own schema of an expression
kernels           Kernels: kernels by name, each what it takes and a call
names             the meaning of $expr, $value, $arg and $kernel, and where each is put
block             Block, Input; Sink; Write; WriteFiles, Directory
registry          Registry: blocks by name behind one erased type, and their schemas
pipeline          Pipeline: what check returns, and what a caller may ask of it
check             check(): file, unfold, read, graph, targets, columns
```

Each rule below is pinned by a test in `docs_polaroid/core`, named after the rule. Beside some rules the
handbook shows the test that explains it, cut down to the lines that matter.

== Ids

- *A node and a frame have different names.* A node is `split`. A frame is one output of a node:
  `split/train`. A wire and an entry of `keep` name a frame, and a fault names a node.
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
    [`File`], [the document as a whole: JSON that does not read, an id or a name that is refused,
      the output directory, a named expression that is no expression. It names no node],
    [`Graph`], [the wires: a wire that names nothing, too many wires, a node on a loop, a circle
      of groups, a group of a plugin refused whole, a read of a faulty node, and the reason an
      incomplete node waits],
    [`Args`], [the args of one node: an unknown block, args that do not read, a name or a hole,
      a refusal of `valid`, its `enabled`, a target or a source refused by itself],
    [`Plan`], [a refusal of `plan`],
    [`Columns`], [Polars cannot tell the columns of a plan, or kept or collected rows have other
      columns than the check found],
    [`Output`], [the output directory of a run, about no node: it is refused, cannot be made,
      locked or cleared, another run holds it, or old targets in it wait for a person],
    [`Run`], [a run refused or failed: a source that is a target of the run, a writer asked to
      write twice or with nothing to write, a collect or a write that fails; with no node, Polars
      failed while it told the columns of a plan or ran the plans],
    [`Panic`], [a panic in a block or in Polars, caught],
  )
}

- *A refusal is what a block returns.* It knows its args but not its node.
  `Refusal::at(pointer, why)` is about one arg, and `Refusal::of(why)` about none. `?` on a
  Polars error gives a refusal about no single arg, with the first paragraph of Polars' message as
  the reason.
  #example("core/fault.rs", "a_refusal_is_about_one_arg_or_about_none")
- *A fault of Polars is the first paragraph of its message.* That says what is wrong. After a blank
  line Polars writes its own plan, whose steps the file does not have, and advice about arguments of
  Python.
  #example("core/fault.rs", "a_fault_of_polars_is_the_first_paragraph_of_its_message")
- *The core turns a refusal into a fault* by adding the stage it was refused in, and later the
  node. The block knows neither.
  #example("core/fault.rs", "a_refusal_becomes_a_fault_of_its_stage_and_keeps_its_arg_and_row")
- *`row` is the row of the node's own frame that was refused,* counted from 0. The `write` of a
  `Write` or of a `WriteFiles` may set it in its refusal. `Refusal::at` and `Refusal::of` leave it
  out, and no fault the core makes itself has one.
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
- *The panic of an `unwrap` in Polars is the sentence of its error,* without the code around it.
  #example("core/fault.rs", "the_panic_of_an_unwrap_in_polars_is_the_sentence_of_its_error")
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
    { "id": "left", "block": "export", "inputs": ["trips/frame"], "args": {},
      "with": { "keep": { "$expr": "is_long" } } }
  ],
  "keep": ["left/written"],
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
    [`directory`], [the output directory, a relative path inside the file's own directory: see
      "Blocks that write"], [read as `out`. Never written as `out`],
    [`nodes`], [a list of nodes], [never. It may be empty],
    [`keep`], [the kept frames, each as `node/output`: each is collected whole into memory
      before anything reads it, and its readers start from those rows instead of the plan above.
      Nothing of them is written to disk. In Python it is `df = lf.collect()` followed by
      `df.lazy()`. A caller collects them level by level and plans the rest from their rows: see
      "Kept frames"],
      [when there are none],
    [`expressions`], [expressions by name, each as Polars writes an expression in JSON], [when
      there are none],
    [`values`], [plain JSON by name], [when there are none],
    [`groups`], [groups by name: each is a `nodes` list, and the `defaults` of its holes, left
      out when there are none: see "Defaults"], [when there are none],
    [`ui`], [anything. The core carries it and never reads it], [when it is null],
    table.cell(colspan: 3)[*A node*],
    [`id`], [its name in its list], [never],
    [`block`], [the name of a block of the registry, of a group of the file, or of a group of a
      plugin, such as `utils.sample`: see "Groups of plugins"], [never],
    [`inputs`], [for each input, the frame it reads as `node/output`, or `null` where it is not
      wired], [when it is empty],
    [`args`], [what the block is given], [read as `{}`. Always written],
    [`with`], [what each hole of the node is given, by the name of the hole], [when it is empty],
    [`enabled`], [`true`, `false`, or a name that resolves to one: see "A node that is not
      enabled"], [read as `true`. Never written as `true`],
    [`ui`], [anything, as above], [when it is null],
  )
}

- *A document promises nothing until it is checked.* Its fields are public and anything can be
  put in them. Loading a file fills the fields and does nothing more: every other rule of the file
  belongs to `check`.
- *A field that is never left out must be there:* `polars` and `nodes` in the file, `nodes` in a
  group, `id` and `block` in a node. A file without one is refused with "missing field `nodes`".
- *Empty fields are left out when the file is written,* but `args` is always written. A node
  without args is read as having `{}`, and is written with `"args": {}`.
  #example("core/document.rs", "what_is_empty_is_left_out_when_saved_and_args_are_always_written")
- *An input that is not wired is `null`,* and reads as `None`. Every other input is a frame,
  written in full. A bare id or an empty text is refused with "a frame is written `node/output`,
  not `a`".
  #example("core/document.rs", "an_input_that_is_not_wired_is_null_and_a_node_without_args_has_empty_args")
- *Every list and map keeps its order,* including `expressions`, `values`, `groups` and `with`.
  So a file is written back in the order it was read.
- *An expression is stored as Polars writes it.* The core has no format of its own for
  expressions. It adds the references of the names and nothing else.
- *`ui` belongs to the caller.* The editor keeps the place of each card there, and the tags of
  names. The core carries it, in the file and in each node, whatever it has, and never reads it.
  A run does not depend on it.
- *A group is a list of nodes under a name,* used as one node by a node whose `block` is that
  name. *Its `defaults` keep their order, and are not written when there are none.*
  #example("core/document.rs", "a_group_keeps_its_defaults_in_their_order_and_writes_none_when_empty")
- *Expressions, values and groups share one set of names.*

=== Loading and saving

- *`load` reads the file at a path.* Anything it cannot read is a fault at stage `File` that names
  no node. Its reason gives the path, the line and the column, then the problem:
  ```
  plant.json, line 4, column 39: unknown field `inptus`, expected one of `id`, `block`, …
  ```
  #example("core/document.rs", "json_that_does_not_read_is_refused_with_the_path_the_line_and_the_column")
- *`load` refuses*
  - *anything that is not a file,* such as a directory, a FIFO or a device, with "it is not a
    file", before it is opened. A FIFO would wait for a writer, and `/dev/zero` never ends;
    #example("core/document/file.rs", "a_fifo_is_refused_before_it_is_opened_so_loading_it_does_not_wait_for_a_writer")
  - JSON that does not read, a missing field, and a field of the wrong kind. The file is read
    as JSON up to its first mistake before its text is stored, so a data file given by mistake is
    refused at its first byte and not read whole;
    #example("core/document/file.rs", "a_megabyte_that_is_not_json_is_refused_at_its_first_byte")
  - *an unknown field,* in the file, in a node and in a group, so that a typo is not read as
    nothing;
    #example("core/document.rs", "a_field_that_is_not_known_is_refused_in_the_file_in_a_node_and_in_a_group")
  - *a frame without its output,* wherever a frame is expected;
  - *a key repeated in one object,* at any depth and in `ui` too, with "the key `far` is there
    twice". JSON would let the last one win, and nothing is merged. Only reading the text can see
    this: a `Value` has each key once. `read` reads a file by all these rules into any type, and
    `load` is `read` with the fault said after the path, as the reading of a group file is `read`
    with its own sentences (@library);
    #snip("../polaroid_core/src/document/file.rs", item("Unread"), item("read", body: false))
  - *a value nested deeper than 128,* as serde refuses it in any field: "recursion limit
    exceeded". So no step of `check` meets a value of a loaded file deeper than that. `defaults`
    that are no object are a field of the wrong kind: "invalid type: sequence, expected a map".
    #example("core/document.rs", "defaults_that_are_not_an_object_or_nest_too_deeply_are_refused_when_the_file_is_read")
- *A mark of the byte order at the start of a file is passed over.* Tools of Windows write one, and
  no text editor shows it. `save` writes none.
  #example("core/document.rs", "a_mark_of_the_byte_order_at_the_start_of_a_file_is_passed_over")
- *A file for another version of Polars is read as it is.* `check` refuses it as a whole, with a
  fault at stage `File`: "the file is for Polars 0.20.0, and this is Polars 0.55.2". No file is
  converted by itself; the window offers to take it for this one (@gui).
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
- *A schema says whether it takes an expression or null, and its type but for null:* `is_expr`,
  also where it is one part of an `allOf`, `takes_null` and `json_type`; `follow` returns what is
  behind its `$ref`. A form asks these first of every place it draws (@form).
  #example("core/schema.rs", "a_schema_says_whether_it_takes_an_expression_or_null_and_its_type_but_for_null")
- *A schema may bring its own `$defs`,* as the schema of a kernel's kwargs does. It stays so,
  and each `$ref` in it is followed into its own defs when a place is asked, so a schema whose
  defs are shared stays the size it is written. When the entry is made, each def is visited once,
  and a `$ref` back into a def it is inside is cut, so that no walk goes round. A `$ref` that names
  no def takes anything.
- *A place of such a schema can be cut out on its own:* each `$ref` in it is replaced by its def,
  and a `$ref` inside that def takes anything. A hole takes such a schema, since the defs of the
  place it is read in are others.
- *A place takes one of seven kinds:* an expression where its schema is a `$ref` to `Expr`, text, a
  number, true or false, a list, anything, or nothing. Of a list only that it is one is checked, not
  its items. An object and a schema that says nothing take anything, and the schema `false` takes
  nothing. A place whose schema is an `allOf` takes null only where every part of it does.

== Names

A file can give an expression or a value a name, and use the name in the args of any node.
`resolve` returns a node's args with every name resolved, ready to be read into the block's type,
so a block never sees a name. The module `names` is public, so that other crates can use it. What
names resolve against is one argument, `Names`: the document, for its expressions, values and
groups, and the kernels. These functions are for a document that `check` accepted: they do not
look at the file as a whole, as "The file as a whole" says `check` does first.

#snip("../polaroid_core/src/names.rs", item("Names"))
#snip(
  "../polaroid_core/src/names/resolve.rs",
  item("resolve", body: false),
  item("given", body: false),
  item("holes", body: false),
)

The tests of this section share a few helpers in `docs_polaroid/core/names.rs`. They write expressions as
Polars writes them, give a few blocks a schema as a registry would, and give the names of a shop.

=== How a name is written

A reference is a JSON object with one of four keys. It can be put wherever the thing it names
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
    [a kernel's call], [`{"$kernel": "utils.agg_lists"}`], [`inputs`: a list of expressions.
      `kwargs`: what resolves to an object],
  )
}

- *`at` is a JSON pointer* into the value: `{"$value": "bands", "at": "/cheap/hi"}` is `10`. A
  row of a list is named by its number, `"/0"`, and a `/` in a key is written `~1`. A pointer is
  empty or starts with `/`. With any other text, such as `"1"`, the object is no reference.
- *`part` is `"keys"` or `"values"` of an object,* each as a list.
- *An object with one of the four keys and a field its kind does not take is no reference,* and
  neither is one whose name is not text, whose `with` is not an object, or whose `inputs` is not
  a list. Such an object is not read as plain JSON: it is refused, wherever it is. `kwargs` of any
  kind keep the reference, and the call refuses those that are no object.
- *Where an expression is taken, a value is written under a literal:*
  `{"Literal": {"$value": "far"}}`. Where plain JSON is taken, such as the `n` of `limit`, it is
  written bare.
- *A name is a reference, bare or under a literal.* What reads or edits a file asks `name`,
  so that a value is the same name wherever it stands.
  #snip("../polaroid_core/src/names.rs", item("name"))
  #example("core/names/reference.rs", "a_name_is_a_reference_bare_or_under_a_literal")
- *A reference reads as text:* `@bands.cheap.hi`, `@ladder[0]`, `@bands.keys`, and `$x` for a
  hole. A call reads as the name it calls, and a kernel's call as the kernel's name,
  `utils.agg_lists`. Reasons use this text, and the file has the object.
  #example("core/names/reference.rs", "a_reference_reads_as_text_by_its_name_and_the_part_it_reads")
  #example("core/names/reference.rs", "a_kernel_call_is_a_reference_with_inputs_and_kwargs_and_reads_as_its_name")
- *`reference` reads one, a kind says its key, and `holes_in` names each hole of a value,* once
  for each place it stands in, those a call is given among them. `hole_names` names the holes of a
  group, each once. An editor renames a name and
  lists the holes of a node with these (@edit), so it never decides on its own what a reference
  is.
  #example("core/names/reference.rs", "a_kind_says_its_key_and_the_holes_in_a_value_are_named_once_for_each_place")
- *`fill` writes into a value what its holes are given,* and leaves every other name: a hole
  becomes what it is given or the part of it that it reads; given a name, it becomes that name
  reading the same part; under a literal, a value becomes the literal it is. A node filled so
  resolves to what its `with` gave, which is how an editor ungroups a card (@edit). A part of
  the keys of a value, or of an expression, is refused, since no name writes it.
  #example("core/names/fill.rs", "a_filled_hole_is_what_it_is_given_or_the_part_of_it_that_it_reads")
  #example("core/names/fill.rs", "a_hole_given_a_name_becomes_that_name_reading_the_same_part")
  #example("core/names/fill.rs", "a_hole_under_a_literal_is_filled_with_the_literal_of_a_value_or_the_name_it_is_given")
  #example("core/names/fill.rs", "a_node_with_its_holes_filled_resolves_to_what_its_with_gave")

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
- *A missing name is said with the name that asks for it:* "`gross`: no expression is called
  'rate'", where `gross` names `rate`. A name that a node itself asks for has none before it.
  #example("core/names/resolve.rs", "a_missing_name_is_said_with_the_name_that_asks_for_it")
- *An expression with no reference left must read as a Polars expression,* or it is refused with
  "`three` is no expression: …". A named expression with no reference in it is also checked where
  it stands, as a fault of the file: see "The file as a whole". One with a hole or a name in it is
  read only where a node uses it, since it cannot be read without what fills it.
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
- *`taken` returns what each hole of a value takes, also where the check refuses it.* A window
  draws what a hole is given by it, before a check has answered. What is refused ends the walk, so
  a hole that first stands after it takes anything.
  #snip("../polaroid_core/src/names/holes.rs", item("taken"))
  #example("core/names/holes.rs", "taken_returns_what_each_hole_of_a_value_takes_also_where_the_check_refuses_it")

=== Kernels

A kernel is a computation over columns that a library gives Polars (@plugin). A file calls one by
its name with `$kernel`, and the core makes the call through the table of kernels that the caller
hands `check`: each name with the names of its inputs and the JSON schema of its kwargs, and a call
that makes Polars' expression from the inputs and the kwargs.

```json
{ "$kernel": "utils.agg_lists", "inputs": [{ "Column": "values" }],
  "kwargs": { "list_length": 4, "aggregation": "mean", "empty": "null", "strict": true } }
```

#snip(
  "../polaroid_core/src/kernels.rs",
  item("Takes"),
  item("kernel", body: false),
  item("refused", body: false),
  item("new", body: false),
  item("list", body: false),
)

- *The table has two kinds of entry:* a kernel, made with `kernel`, and a refusal, made with
  `refused`, which says why a name cannot be called. A refusal of a name such as `utils` also
  covers each `utils.<x>` that has no entry of its own, since the kernels of a plugin that is not
  loaded are not known; a name with an entry of its own is that entry.
  #example("core/kernels/table.rs", "a_refusal_covers_each_name_of_its_family_that_has_no_entry_of_its_own")
- *A name given twice keeps its first entry,* so a caller lists its entries in the order of
  precedence, as `find` lets the first plugins directory win a name.
- *The table lists each kernel with what it takes, in the order given:* the names of its inputs and
  the schema of its kwargs, which carries its own `$defs`, as "Schemas" says. A refusal is listed
  with why.
  #example("core/kernels/table.rs", "the_table_lists_each_kernel_with_what_it_takes_in_the_order_given")
  #example("core/kernels/table.rs", "a_deep_schema_whose_defs_are_shared_is_checked_at_once_and_its_hole_cuts_the_refs_below_it")
- *A kernel's call is resolved where it stands, from the inside out:* first its inputs and kwargs,
  in the scope it is in, so that they may be names, holes, calls of functions and other kernels'
  calls; then the call; then the expression it makes is cast by its place, as a named expression
  is. So a kernel's call may stand in the args, in a named expression, in a function, in a value,
  in a `with`, and as the input of another.
  #example("core/kernels/calls.rs", "a_kernel_call_may_take_another_as_an_input_and_the_inner_is_made_first")
- *Each input of a kernel is given, and none more.* A call that lacks one is refused with its name,
  "`t.sum` takes `column`, which is not given", also where `null` is written in its place, and a
  call of too many with their number, "`t.sum` takes 1 input, and 2 are given".
  #example("core/kernels/refused.rs", "each_input_of_a_kernel_is_given_and_none_more")
- *An input is an expression, and the kwargs are an object of plain JSON.* The kwargs may be left
  out where none is required. An input that is no expression is refused: "`t.scale`: `column` is the
  number 5, where an expression is taken". The kwargs may be written whole as a name or a hole, and
  what they resolve to must be an object, however they are written: "`t.scale`: `kwargs` is the
  number 5, where an object is taken", or "… is an expression, …" for an object that Polars reads
  as one.
  #example("core/kernels/kwargs.rs", "kwargs_that_are_no_object_are_refused_alike_however_they_are_written")
- *The kwargs are checked as what a call gives a function,* in the same words, against the
  kernel's schema, at its top level only: a kwarg it requires that is not given,
  "`utils.agg_lists` takes `empty`, which is not given"; one of the wrong kind; and one it does
  not list, unless it takes more. A schema that lists no `properties`, such as `true`, `{}` or an
  `anyOf`, takes any kwargs, though those it requires are still needed. `null` is taken where the
  kwarg's schema takes null, whatever its kind. An expression where a number, a text or a flag is
  taken is worked out first.
  #example("core/kernels/calls.rs", "a_kwarg_may_name_a_value_or_be_an_expression_worked_out_to_the_number_it_takes")
  #example("core/kernels/kwargs.rs", "null_is_taken_where_the_schema_of_a_kwarg_allows_it_and_refused_where_it_does_not")
  #example("core/kernels/kwargs.rs", "a_schema_that_lists_no_properties_takes_any_kwargs_and_its_required_ones_are_still_needed")
- *A finer rule is the kernel's own,* such as the value of an enum, a minimum, a nested shape, or a
  whole number where an integer is meant: the core takes `4.0` as a number there. A kernel of a
  plugin reads its kwargs when Polars asks for the columns, so its refusal is a fault at stage
  `Columns` that names the node and has no pointer (@library).
- *A kernel's call is pure:* the same inputs and kwargs give the same expression, and it reads and
  writes nothing. The core may call it more than once in one check. Its refusal is "`t.picky`:
  `/factor`: is too big" when it names a place, and a panic in it is a fault at stage `Args`:
  "`t.boom` panicked: boom".
- *A hole in a kernel's call takes its schema from the kernel:* an input takes an expression, and
  a kwarg the schema of that kwarg, cut out on its own. This types the holes of a function and of
  a group, and a use may give such a hole a kernel's call of its own.
  #example("core/kernels/groups.rs", "a_use_may_give_a_kernel_call_to_a_hole_of_its_group")
- *A call with a hole still open is not made.* A function or a group checked alone looks the
  kernel up and checks what it can; the call is made where the hole is filled.
  #example("core/kernels/groups.rs", "a_function_with_an_open_hole_in_a_kernel_call_is_checked_alone_without_the_call")
- *The core knows nothing of where the table comes from:* `polaroid_library` builds it from the
  plugins it found and loaded (@library), and the tests build one from closures of their own.

=== What a node and a use give

A node may have a hole in its args, and so may the nodes of a group. The `with` of the node gives
it, or else the `with` of the use of the group the node is in.

```json
{ "id": "top", "block": "limit", "args": { "n": { "$arg": "s", "at": "/most" } },
  "with": { "s": { "$value": "left" } } }
```

- *The `with` of a node is checked first:* an entry that no hole of its args or of its `enabled`
  reads is refused before anything else, with no pointer, as "`out` takes no `tax`". A hole of a
  node does not reach into a function, which has its own holes.
- *What a `with` gives is resolved where it is, and each hole reads its part of it:* `top` reads
  `$s` at `/most`, and `directory` of the same value is never read. So one value can serve every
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
- *A hole given `null` is given.* Under a literal it is the null literal; anywhere else it is
  `null` where the hole stands, which the block takes where its args take null and refuses where
  they do not. Only a hole left out of the `with` is not given, and only such a hole takes its
  group's default.
  #example("core/names/uses.rs", "a_hole_given_null_is_given_and_is_null_where_it_stands")
- *A use gives every hole of its group that has no default, may give a hole that has one, and
  gives nothing else* (see "Defaults"). The holes of a group are those its nodes leave open and
  those in the `with` of its nodes, in the order each first appears. `gives` checks, in this
  order: a hole that is not given and has no default, an entry no hole takes, an entry that does
  not resolve.
  #example("core/names/uses.rs", "a_use_gives_every_hole_without_a_default_may_give_one_with_a_default_and_nothing_else")
- *An expression that a node or a use gives is worked out where a number is taken,* and the
  reason names the use that gave it: "`$n`, given by `u`, is no number, which `n` takes".

- *The holes of a group take their schemas from the blocks they stand in,* which only the
  registry knows, so `check` types them: see "The holes of a group".

=== A value where an expression is taken

- *Under `Literal`, a value becomes the Polars literal it is.* A number, a text, a flag or null is
  the literal of its kind, as Polars writes it.
- *A list of one kind is a column of that kind,* and its whole numbers are 64 bits wide: an
  `Int64`, or a `UInt64` above the largest `Int64`. Whole numbers among other numbers are floats.
  A list of lists is a column of lists, and a list of objects a column of structs.
  #example("core/names/literal.rs", "a_list_of_one_kind_is_a_column_of_that_kind_and_its_whole_numbers_are_64_bits_wide")
- *A whole number above the largest `Int64` is a `UInt64`,* alone and in a list, as Python reads
  it, and never a float.
  #example("core/names/literal.rs", "a_whole_number_above_the_largest_int64_is_a_uint64_alone_and_in_a_list")
- *An object is one struct with its fields in their order,* all the way down: an object in it is
  a struct, and a list in it is one list value.
- *A list of mixed kinds is no literal:* "`@mixed` is no list of one kind, which a literal takes".
  *Nor is an expression:* "`@column` is an expression, which is no literal". A named expression
  under `Literal` is refused too: "`@rate` is an expression, and a literal takes a value".
- *A part of what a hole is given is a literal under a literal,* as a part of a value is.
  #example("core/names/literal.rs", "a_part_of_what_a_hole_is_given_is_a_literal_under_a_literal")
  #example("core/names/literal.rs", "a_part_of_a_value_is_a_literal_in_an_expression")
- *A list whose values Polars would cast to one type is refused,* where Python casts them without
  a word: there `[[1], [2.5]]` is `[[1], [2]]`, and `[{"a": 1}, {"b": 2}]` loses the field `b`.
  "the values are not of one type: \`[1]\` would be cast to list[f64]; write every number of the
  nested lists as a float if one is, and every field in every object". A null, also inside a list
  or an object, and an empty list fit any type and are taken.
  #example("core/names/literal.rs", "series_refuses_a_list_whose_values_polars_would_cast_to_one_type", "series_reads_nulls_empty_lists_and_a_float_among_whole_numbers")
- *A whole number above the largest `Int64` beside a smaller one is refused too,* since Polars
  would make both floats.
  #example("core/names/literal.rs", "a_whole_number_above_the_largest_int64_beside_a_smaller_one_is_refused")
- *`series` turns a list of plain JSON values into a column by these rules,* for a block whose
  values are written in the pipeline file, such as the built-in `table` (@builtins).
  #example("core/names/literal.rs", "series_turns_a_list_of_json_values_into_a_column_by_the_same_rule")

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
  refused, and so is any result of $2^63$ or more, whole or not: "`half` is no whole number, which
  `n` takes". A whole number above the largest `i64` is a number where any number is taken.
- *Only an expression at a number, a text or a flag is worked out.* One at a place the schema does
  not describe, or in a list of expressions, stays an expression. An entry of a map takes an
  expression as its entries take it.
- *A kernel's call is an expression,* and is worked out where a value is taken as a named
  expression is. A call on literals gives its one value, and one that reads a column is refused.
  #example("core/kernels/calls.rs", "a_kernel_call_where_a_number_is_taken_is_worked_out_as_an_expression_is")
- *An object that a hole is given is worked out as if it were named there.* Anything else a hole
  is given is left as it is, as a value is, for the block to refuse.

=== What is refused

A fault of a name is a fault of the node that uses it, at stage `Args`, and its pointer is the arg
that has the reference. An entry of a node's `with` that no hole reads has no pointer. The test
`each_row_of_the_table_is_refused_with_its_reason_at_its_arg` in
`docs_polaroid/core/names/refused.rs` goes through every row of names, and
`each_way_a_kernel_call_is_refused_with_its_reason_at_its_place` in
`docs_polaroid/core/kernels/refused.rs` every row of kernels' calls but the last, which has a test
of its own beside it. A fault inside a kernel's kwargs starts with the kernel's name.

- *A call of a function that no plugin has says whether the plugin is there.*
  #example("core/kernels/refused.rs", "a_call_of_a_function_that_no_plugin_has_says_whether_the_plugin_is_there")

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
    [a kernel the table does not have], [#raw("the plugin `t` has no function `nope`")],
    [a kernel the table refuses], [#raw("`off.sum`: the plugin `off` is found and not loaded")],
    [an input not given], [#raw("`t.sum` takes `column`, which is not given")],
    [an input too many], [#raw("`t.sum` takes 1 input, and 2 are given")],
    [an input that is no expression], [#raw("`t.scale`: `column` is the number 5, where an expression is taken")],
    [a kwarg required and not given], [#raw("`t.scale` takes `factor`, which is not given")],
    [a kwarg the schema does not list], [#raw("`t.scale` takes no `lenght`")],
    [kwargs that are no object], [#raw("`t.scale`: `kwargs` is the number 5, where an object is taken")],
    [a kwarg of the wrong kind], [#raw("`t.scale`: `factor` is the text \"two\", where a number is taken")],
    [an expression in a kwarg that is no number], [#raw("`t.scale`: `n` is no number, which `factor` takes")],
    [a fault of a name in a kwarg], [#raw("`t.scale`: no value is called 'gone'")],
    [a hole in a kwarg that nothing gives], [#raw("`t.scale`: `$x` is not given")],
    [a refusal of the kernel's call], [#raw("`t.picky`: `/factor`: is too big")],
    [a panic in the kernel's call], [#raw("`t.boom` panicked: boom")],
    [a kernel's call under `Literal`], [#raw("`t.sum` is an expression, and a literal takes a value")],
    [a kernel's call with a field it does not take], [#raw("{\"$kernel\":\"t.sum\",\"at\":\"/x\"} holds `$kernel`, and is no reference")],
    [an expression that cannot be written as JSON], [#raw("`t.opaque`: its expression cannot be written as JSON: …")],
  )
}

== Blocks

A block is a type whose fields are a node's args. The core reads a node's args into that type,
asks it for a plan, and asks a block that writes to write. Everything a block can do is in four
traits. The first is the block itself:

#snip("../polaroid_core/src/block.rs", item("Block"), item("Input"))

The tests of this section and the next use small blocks of their own, in
`docs_polaroid/core/blocks.rs` and its directory: a block of literal columns, a block that reads a
CSV file, a block that makes a row of the path it was handed, a filter, a join, a split, a block
that records the rows of its input at each call of `plan`, a sink, a write of one file, a write of
many files, and a block that panics. The runner's tests (@run) use some of them too.

- *A port is called `frame` unless its block names it.* A block has `N` inputs and `M` outputs.
  `plan` takes one `Input` for each name in `INPUTS` and returns one plan for each name in
  `OUTPUTS`, so a block that returns the wrong number does not build. Most blocks have one input
  and one output, which is the default. Two inputs of one name are a mistake, and so are two
  outputs, so a block that has two names both.
  #example("core/block.rs", "a_port_is_called_frame_unless_its_block_names_it")
- *`plan` is given the plan and the columns of each input,* and returns a plan for each output. It
  takes `&self`: it is called once to find the columns and again to build the plan that runs.
  #example("core/block.rs", "plan_is_given_each_input_and_gives_a_plan_for_each_output")
- *The columns of a block's outputs depend on its args and the columns of its inputs, never on
  rows.* So `plan` over frames that have the right columns and no rows tells the columns of
  every output, and reads no data.
  #example("core/block.rs", "plan_finds_the_columns_of_each_output_from_frames_without_rows")
- *A rule about columns is tested in `plan`,* which returns a `Refusal` at the arg it is about. It
  becomes a fault of the node at stage `Plan`.
  #example("core/block.rs", "a_rule_about_columns_is_a_refusal_of_plan_at_its_arg")
- *`valid` judges the args alone,* once they are read. Its refusal is a fault of the node at stage
  `Args`. Most blocks have no such rule and leave it out.
  #example("core/block.rs", "valid_judges_the_args_alone")
- *`reads` names the files a block reads, each with whether Polars reads it as a glob, and the core
  does two things with them:* it keeps them as written, each with that answer, to compare them with
  the files that nodes write and to name them in a fault, and it joins each one in the block's own
  field to the pipeline's directory before the block plans. Polars opens a file only when a plan is
  collected, so the plan of a file that is not there builds.
  #example("core/block.rs", "reads_names_the_files_a_block_reads_and_its_plan_opens_none")
- *A relative path starts at the pipeline's directory, which the program hands `check`;* an absolute
  path stays as it is, and a `..` stays in the joined path, not worked out: `../trips.csv` in
  `/data/plant` reads `/data/plant/../trips.csv`. So two pipelines in two directories are checked in
  one process and each reads its own files. A file moved with its data reads the same, unless a hive
  column comes from a `key=value` directory above the pipeline's directory (@builtins-sources). *A
  `~` is a name like any other:* polaroid does not expand it, and Polars' scans do not either, so
  `~/trips.csv` is a directory `~` in the pipeline's directory.
  #snip("../polaroid_core/src/block.rs", item("read_from", body: false))
  #example("core/check/read/directory.rs", "a_relative_path_starts_at_the_pipelines_directory_a_tilde_too_and_an_absolute_one_is_kept", "two_pipelines_in_two_directories_are_checked_in_one_process_and_each_reads_its_own_file")
- *A relative source of a file with no place is refused,* at stage `Args`: "the file is not saved
  yet, so the source `trips.csv` has no directory to start from: save the file, or give the whole
  path". The program hands `check` no directory then. The empty directory is another thing: it is
  that of a file given by its bare name, in the working directory.
  #example("core/check/read/directory.rs", "a_relative_source_of_a_file_with_no_place_is_refused")
- *The directory is escaped where a path is a glob,* `data [old]` as `data [[]old[]]`, so that
  Polars reads the directory's name as a name and only the path's own `*`, `?` or `[` as a glob.
  A directory whose name is no text is not escaped, and Polars refuses it, so a glob in it is a
  fault and never another directory's files. The block hands the core and Polars the same answer,
  from one method; `globbed` is Polars' own rule of a glob.
  #example("core/check/read/directory.rs", "the_pipelines_directory_is_escaped_where_a_path_is_a_glob_so_that_its_name_stays_a_name")
- *A path read as plain text is joined as it is, and compared by its name:* its names are escaped
  only where they are matched against a target, so `out/rows [1].csv` clashes with the target
  `rows [1].csv`, also in an output directory `out [x]`, and a fault names it as written.
  #example("core/check/read/directory.rs", "a_path_read_as_plain_text_is_joined_as_it_is_and_kept_as_written_with_its_answer")
  #example("core/check/targets/sources.rs", "a_source_read_as_plain_text_is_compared_by_its_name_and_one_read_as_a_glob_by_what_it_matches")
- *A block is `Send` and `Sync`,* so that the registry and the blocks read from it can be shared
  between threads by its callers, *and `'static`,* so that the registry can keep every block
  behind one type.

=== Blocks that write

A block that writes implements one more trait, one for each way to write: `Sink`, `Write` or
`WriteFiles`. Each names its `target`, a file or a directory, and a run replaces each target whole:
a file by a file, a directory by a directory.

- *A run writes only inside one output directory,* and never writes or deletes outside it. The
  pipeline file names it as a relative path inside its own directory, `"directory": "results"`, and
  it is `out` when the file names none. The pipeline tells it as the file names it, and the program
  joins it to the file's directory and opens it. A directory anywhere else is given from outside the
  file: a program opens another directory, and a pipeline file can never ask for one. Every target
  is a relative path inside the output directory. Reads are free: any path, a relative one starting
  at the pipeline's directory, which the program hands `check`.
  #snip("../polaroid_core/src/pipeline.rs", item("directory", body: false))
- *A block is given an open file and never a path,* so it does not learn where its file really is.
  The runner creates every file new and hands it over open; in swap mode, the default, it creates
  them in a fresh directory of its own and moves them to their targets only when the whole run
  succeeded. The built-in blocks never open, list or delete a path of their own. A block is trusted
  code, and nothing stops its own code from doing so (@run).
- *With `Sink`, Polars writes,* row by row as the rows arrive, so a sink can write more rows than
  the machine can hold. The block only names its file and the format: the runner calls Polars'
  `sink` with the file it opened. So a sink can neither ignore its target nor refuse late, and a
  rule about its args is tested in `valid`.
  #snip("../polaroid_core/src/block/sink.rs", item("Sink"))
  #example("core/block.rs", "a_sink_names_its_file_and_the_format_polars_writes_it_in")
- *With `Write`, the block's own code writes one file.* `write` is called once, with all the rows
  that `plan` returned and the file opened for it, so a `Write` holds all its rows in memory. Its
  refusal may name the row it is about, counted from 0, and becomes a fault of the node at stage
  `Run`.
  #snip("../polaroid_core/src/block/write.rs", item("Write"))
  #example("core/block.rs", "write_is_given_all_the_rows_and_the_open_file_and_may_refuse_a_row")
- *With `WriteFiles`, the block's own code writes many files into a directory of its own.* Its
  `target` is that directory. It creates each file by a name inside the directory through
  `Directory`, and gets the file back open. The core only declares `Directory`; the runner
  implements it, so the core opens nothing. Its refusal may name the row it is about, as that of a
  `Write` may, and becomes a fault of the node at stage `Run`.
  #snip("../polaroid_core/src/block/write.rs", item("WriteFiles"), item("Directory"))
  #example("core/block.rs", "write_files_creates_each_file_by_its_name_through_the_directory")
- *All three are for a block with one output,* as their type says: `Block<N, 1>`. The readers of a
  node that writes read what `plan` returned.
- *The core checks each target* alone, with every other target, and with the files that nodes
  read, as "Files written and read" says.

== The registry

The registry has every block a program knows, by name. A program makes it once, at its start,
from entries that four plain functions make: `block` for a block that only plans, and `sink`,
`write` and `write_files` for a block that writes. The module `registry` is public, and the root
of the crate names only `Registry`.

#snip(
  "../polaroid_core/src/registry.rs",
  item("block", body: false),
  item("sink", body: false),
  item("write", body: false),
  item("write_files", body: false),
  item("new", body: false),
)

The tests of this section register the tests' blocks with `registry()` from
`docs_polaroid/core/blocks/registry.rs`.

- *A block is registered by its type, under the name a node gives in `block`.* The numbers of its
  inputs and outputs are read off its one `impl` of `Block`: the two `_` ask the compiler for
  them. The registry keeps the order in which the blocks were registered.
  #example("core/registry.rs", "a_block_is_registered_by_its_type_under_a_name")
- *The function a block is registered with says whether it writes,* and how: `sink` for a
  `Sink`, `write` for a `Write`, `write_files` for a `WriteFiles`. Nothing is read out of its plan.
  *A sink registered with `block` only plans and never writes:* the traits cannot tell that it
  was meant to write.
  #example("core/registry.rs", "a_sink_registered_with_block_only_plans_and_never_writes")
- *`input` and `output` are in every registry,* first. They are the blocks by which a group takes
  and gives frames, of one type of the core's, `GroupPort`: each reads one frame called `frame` and
  hands it on, and neither has fields. A program may not register a block of either name.
  #example("core/registry.rs", "input_and_output_are_in_every_registry_and_hand_one_frame_on")
- *A block registered wrongly makes `Registry::new` panic with the reason.* Every entry is
  written in the program and registered once at its start, so a mistake can only be mended in
  the code, and a `Result` would only make every program unwrap it. The mistakes are a name that
  is taken, a name or an output with a `/`, a name with a `.`, which only a group of a plugin
  has, a port without a name, two inputs or two outputs of
  one name, and args whose schema flattens a map or an enum. A frame is split at its last `/`,
  so an output has none, and a flattened map or enum hides which keys a block knows.
  #example("core/registry/mistakes.rs", "a_block_registered_wrongly_panics_with_the_reason")
- *A registry and a block read from it can be shared between threads.*
- *`plugin` adds a plugin and its groups,* each used as `<plugin>.<group>` (see "Groups of
  plugins"). Groups are data that a program finds on disk, not code, so they never make it panic:
  a mistake in one is a fault at each use. The registry keeps the groups by plugin, so adding a
  plugin again replaces it. `groups` lists them by their full names, for an editor to show.
  #snip("../polaroid_core/src/registry/plugins.rs", item("plugin", body: false), item("groups", body: false))
  #example("core/check/plugins.rs", "adding_a_plugin_again_replaces_its_groups")

- *A file never wires an `input` node, and a use has no ports of its own.* `check` gives an
  `input` node the wire of its use when it unfolds the group: see "Groups unfolded".

=== The schemas of the args

- *Each block's args have a JSON schema, made from its type,* and found by the block's name. The
  doc comment of the type is the help of the block, and the doc comment of a field is the help
  of that field.
  #example("core/registry/schema.rs", "the_schema_of_a_blocks_args_is_found_by_its_name_with_its_doc_comment_as_help")
- *Every schema points into one `$defs`,* which `defs()` returns. Polars' own schema of an
  expression is made first, so `Expr` and what it points into keep their names, and a block's
  type whose name is taken by then gets a number, as `Expr2`.
  #example("core/registry/schema.rs", "the_schemas_share_one_defs_in_which_polars_expression_keeps_its_own_names")
- *A type whose name is taken is read through its own schema:* the args of such a block are
  checked against `Expr2`, and not against Polars' `Expr`, so a key that `Expr2` does not list is
  refused.
  #example("core/registry/schema.rs", "a_type_whose_name_is_taken_is_read_through_its_own_schema")
- *An expression in a block's args points at Polars' `Expr`,* the name that the walk of a schema
  looks for. So a place in a block's args takes an expression exactly where Polars' type is.
  #example("core/registry/schema.rs", "an_expression_in_args_points_at_polars_own_schema_of_an_expression")
- *The schema of the `input` and `output` blocks is an object with no fields,* with its doc
  comment as help.

=== Reading the args of a node

`read` reads a node's args, with every name already resolved, into its block, checks them, and
joins the paths the block reads to the pipeline's directory. What comes back is an `Erased`: the
block behind one type, with the files it reads as written and the file it writes.

#snip("../polaroid_core/src/registry.rs", item("read", body: false))
#snip(
  "../polaroid_core/src/registry/erase.rs",
  item("Erased", body: false),
  item("Writes"),
  item("reads", body: false),
  item("target", body: false),
)

- *A key that the block's schema does not list is refused at its place,* with "there is no field
  `middle`". This holds at every depth where the schema lists the fields of an object: in each
  entry of a map, in the payload of a variant, and inside Polars' expressions, whose own types
  refuse no key. So a block needs no `deny_unknown_fields`.
  #example("core/registry/unknown.rs", "a_key_that_the_schema_does_not_list_is_refused_at_its_place")
- *A key written under a serde `alias` is refused too.* Serde would read it, but the schema lists
  only the field's own name, and the schema is asked first.
- *A schema that takes any other key, such as a map, refuses none.* The `input` and `output`
  blocks list no fields, so *no key of their args is refused.*
- *Unknown keys are looked for before the args are read,* so an unknown key is refused before a
  value of the wrong kind beside it.
- *A value that does not read is refused at its field, with serde's reason,* such as
  "invalid type: string \"three\", expected u32" at `/n`.
- *A field that is left out or null needs a value, and is refused at its own place:* "\`right\`
  needs a value" at `/predicates/0/BinaryExpr/right`. An item of a list has no name, so its list is
  named.
  #example("core/registry/read.rs", "a_field_that_is_left_out_or_null_needs_a_value_and_is_refused_at_its_own_place")
- *The pointer goes as far as serde names each key and the args have it.* A map key that serde
  reads as a number ends it, and a variant written as text, as `["Column"]`, is refused at
  `/predicates/0`, since the args have no `/predicates/0/Column`. A place that the reason itself
  begins with, as that of an option, is under it. Where the path ends above what is left out or
  null, that is said under the key where the path ends: a field by its own name, a null by the name
  of that key.
  #example("core/registry/read.rs", "the_pointer_goes_as_far_as_serde_names_each_key_and_the_args_have_it")
- *`valid` is called once the args are read,* and its refusal keeps its pointer.
- *A block that is not registered is refused:* "no block is called `nothing`".
- *Every fault of `read` is at stage `Args`, or `Panic`, and names no node.* `check` adds the
  node.

=== Calling a block that was read

- *The files a block reads and writes are known once its args are read,* and so is how it writes:
  `Writes::Sink` with the format, or `Writes::Write` or `Writes::WriteFiles` with the call. Nothing
  is planned for it.
  #example("core/registry/erase.rs", "the_files_a_block_reads_and_writes_are_known_once_its_args_are_read")
- *The caller matches on `target` to sink or to write,* so a block is only ever asked to write in
  the way it was registered. For a sink it hands Polars the format and the file it opened. For a
  write it hands the block's call the file, and for a write of many files the directory.
  #example("core/registry/erase.rs", "the_caller_matches_on_the_target_to_sink_or_to_write")
- *`plan` is given as many inputs as the block reads.* Any other number is refused with "the
  block reads 1 inputs, and 2 were given".
- *A refusal becomes a fault at the stage of its call,* and keeps its arg and its row: `Plan` for
  `plan`, `Run` for `write`.
  #example("core/registry/erase.rs", "a_refusal_of_write_is_a_fault_at_stage_run_with_its_row")
- *A panic in block code is a fault at stage `Panic`,* whether it comes while the args are
  deserialized, or in `valid`, `reads`, `target`, `format`, `plan` or `write`.
  #example("core/registry/erase.rs", "a_panic_in_block_code_is_a_fault_at_stage_panic")

== Checking

`check` takes a document, a registry, a table of kernels and the pipeline's directory, or none for a
file with no place yet, and returns a `Pipeline`. It runs its steps in one order: the file as a
whole, unfolding the groups, reading the args, the graph, the targets and the columns. The pipeline
has what they find.

#snip("../polaroid_core/src/check.rs", item("check", body: false))
#snip(
  "../polaroid_core/src/pipeline.rs",
  item("Pipeline", body: false),
  item("Checked"),
  item("State"),
  item("faults", body: false),
  item("order", body: false),
  item("node", body: false),
  item("kept", body: false),
  item("directory", body: false),
  item("pipeline_directory", body: false),
  item("block", body: false),
  item("holes", body: false),
)

The tests of this section build a file from JSON with the helpers in
`docs_polaroid/core/check.rs`, and check it with the tests' registry and an empty table of kernels,
unless a test gives kernels or plugins of its own.

- *Every document gives a `Pipeline`,* and `check` returns no `Result` and never panics.
- *A check depends on the document, the registry, the kernels, the pipeline's directory, and the
  headers of the files the blocks name.* It reads no rows. A block may read the header of a file
  it names to learn its columns, as Polars does for a scan when it is asked for the columns, so a
  file that is missing is a fault at check. With the same headers, the same document gives the
  same pipeline.
- *A node is in one of three states:* `Sound`, ready to plan; `Incomplete`, waiting for a wire;
  or `Faulty`. `faults` gives the faults of the file, then those of the faulty nodes; an incomplete
  node has none there.
- *Each step finds its faults on its own,* and none changes what another finds, except two: the
  graph does not judge a wire to a use that unfolding or reading found faulty, and the targets are
  judged among the nodes that are sound so far. Each fault of a node names the node
  by its path, and only a fault of its args points at an arg.
- *A node has one fault: the first of its faults in this order of precedence,* whatever step
  finds it:
  + unfolding: a group of a plugin refused whole, a use with more wires than its group has `input`
    nodes, a use that closes a circle of groups, or a wire the file gives an `input` node; then the
    first wire that names no node;
  + a block that is neither a block nor a group, at stage `Args`;
  + reading, at stage `Args`: its args, a kernel's call in them included, its holes or its use, or
    a target or a source refused by itself, then its `enabled`; a panic in block code is at stage
    `Panic`;
  + the graph: a loop, then too many wires, then the first wire to a frame that is not there;
  + the targets, at stage `Args` and at no arg: a source where another node writes, then two
    nodes that write one file;
  + spreading: a read of a faulty node, at stage `Graph`;
  + the columns: a read of a node that the columns step found faulty, at stage `Graph`; a refusal
    of `plan`, at stage `Plan`; then Polars that cannot tell the columns, at stage `Columns`.
  An input that is not wired makes a node incomplete, which ranks below all of these: see
  "Columns".
  #example("core/check/precedence.rs", "a_node_has_the_first_of_its_faults_by_the_order_of_precedence")
- *The faults come in the order of the graph:* the faults of the file first, then the fault of
  each node in `order`.
  #example("core/check.rs", "the_faults_of_the_nodes_come_in_the_order_of_the_graph")

=== The file as a whole

`check` first looks at the file as a whole. Each of these is a fault at stage `File` that names no
node. *The first one found is the only fault,* and the pipeline has no nodes: nothing else is
looked at.

#example("core/check/file.rs", "a_refused_file_gives_a_pipeline_with_its_first_fault_and_no_nodes")

+ *A file for another version of Polars is refused:* "the file is for Polars 0.20.0, and this is
  Polars 0.55.2".
+ *An id is refused by the rules of an id,* in the file and in each group on its own. In a group
  the reason starts with the group: "group `g`: the id `x/y` holds a `/`". One id may be used in
  the file and in a group.
  #example("core/check/file.rs", "an_id_is_refused_in_the_file_and_in_each_group")
+ *A frame in `keep` that names no node of the file is refused:* "'b/frame' in `keep` names no
  node of the file". A path such as `a/inner/frame` names a node of the pipeline, not of the
  file, and is refused too.
+ *A frame in `keep` twice is refused:* "'a/frame' is in `keep` twice".
+ *A name is refused when it is empty or shared,* by the rules of a name, over the expressions,
  the values and the groups together.
+ *A group with the name of a block is refused,* `input` and `output` included: "the group
  `filter` has the name of a block". So every node's block names a block or a group, never both.
  #example("core/check/file.rs", "a_group_with_the_name_of_a_block_is_refused")
+ *A group of the file with a `.` in its name is refused:* "the group `kit.keep` has a `.`, which
  only a group of a plugin has". So a name with a `.` means a group of a plugin and nothing else.
  #example("core/check/file.rs", "a_group_of_the_file_with_a_dot_in_its_name_is_refused")
+ *A file that calls a library by its path is refused:* "the file calls a library by its path
  with `FfiPlugin`, and a file may load none". Polars' own plugin call, an object with the key
  `FfiPlugin`, names a library file, and Polars loads that file, which runs its code, as soon as
  it is asked for the columns or works out a value. So a file someone sent could run any code on
  the reader's machine. The key is refused at any depth of every part Polars may read: the args
  and the `enabled` of every node and each value of its `with`, in the file and in each group,
  each default of a group, and every named expression and value, used or not. The names of the
  holes a `with` gives are not looked at, since Polars never reads them. Only `ui` may have the
  key, since the core never reads it. A plugin is loaded by the person, never by a file.
  A file calls a kernel with `$kernel`, whose expression is made after this step and so is not
  refused; an input or a kwarg
  of `$kernel` that is Polars' own call is in the file, and is refused. A value that holds a
  kernel's call gives the call the table makes, whole or in parts, and no step of resolving makes
  the key `FfiPlugin` from data, so the parts cannot be put back together under it.
  #example("core/check/file/library.rs", "the_call_is_refused_in_every_place_a_file_can_carry_an_expression", "the_call_is_refused_in_a_default_of_a_group_used_or_not")
  #example("core/check/file/library.rs", "a_kernel_call_cannot_carry_the_call_in_and_what_it_makes_is_not_refused")
  #example("core/check/file/library.rs", "a_value_that_holds_a_kernel_call_gives_only_the_call_of_the_table_whole_or_in_parts")

*The document says this fault itself, to whoever knows the names of blocks.* `Document::refused`
takes a function that knows a block by its name, and `check` calls it with the registry's. So a
program with no registry, as the editor's window is, asks the same rules of a file after each
edit (@edit), and they are written once.
#example("core/check/file.rs", "a_document_says_its_fault_as_a_whole_to_whoever_knows_the_names_of_blocks")

*A wrong output directory is a fault of the file too, at stage `File`, but it stops nothing.* When
the file is refused as a whole, the output directory is not looked at. Otherwise its fault comes
first, before the faults of the named expressions and of the nodes, which are all checked. Its
rule is in "Files written and read".
#example("core/check/directory.rs", "a_wrong_output_directory_stops_nothing_and_compares_no_source")

*A named expression with no hole and no name in it that is no Polars expression is a fault of the
file too, and it stops nothing,* whether a node uses it or not: "`three` is no expression: …", at
stage `File`, since it belongs to the file and to no node. These faults come after the output
directory's, in the order of `expressions`. A node that uses such an expression still has its own
fault, at stage `Args`. A value with no reference in it is never wrong on its own: it is put bare
where it is named, and only the place it is put can refuse it. `Pipeline::file` gives the faults of
the file alone, apart from those of its nodes, for a caller that says them in another place.
#example("core/check/file.rs", "a_wrong_named_expression_is_a_fault_of_the_file_that_stops_nothing")

=== Groups unfolded

Unfolding makes a flat list of nodes. *A use is followed by the nodes of its group, each under the
path of the use,* and each wire is led to the node it means: rewritten to name that node by its
path. It reads only ids, blocks and wires, and the groups of plugins in the registry. Of their args
it
reads only whether one calls a library by its path (see "Groups of plugins"). A group used twice is
unfolded twice, under two paths.

#figured(unfolding)

- *The nodes of a group come right after each use, under its path:* `left/rows`, `left/keep`. The
  use stays in the list as a node that reads nothing, and its `is_use` is true.
  #example("core/check/unfold.rs", "the_nodes_of_a_group_come_right_after_each_use_under_its_path")
- *A wire in a group is put under the path:* `rows/frame` in the use `left` reads
  `left/rows/frame`. *A wire to an output of a use is led to the `output` node of that name:*
  `left/written` reads `left/written/frame`.
  #example("core/check/unfold.rs", "a_wire_is_led_under_the_path_and_to_the_output_node_it_names")
  A wire is led so wherever the use is in the list, before it or after it.
- *A reason names a wire as it is written.* What reads the output `written` of the use `left` says
  "reads 'left/written', which is faulty", though the wire leads to `left/written/frame`.
  #example("core/check/unfold.rs", "a_reason_names_a_wire_as_it_is_written")
- *A use has no ports of its own. Its `input` nodes take its wires by place,* the first `input`
  node the first wire, and its `output` nodes are its outputs, by their ids. An `input` node whose
  use has no wire at its place reads none.
  #example("core/check/unfold.rs", "the_input_nodes_of_a_use_take_its_wires_by_place")
- *The file never wires an `input` node.* A wire the file gives one is a fault of that node, "an
  `input` is wired by its use, and 1 wire is given", and the node still reads the wire of its
  use. A `null` is no wire.
  #example("core/check/unfold/refused.rs", "a_wire_the_file_gives_an_input_node_is_a_fault_and_is_dropped")
- *The frames the file keeps are led as wires are.* A frame that the group does not give stays
  a frame of the use.
- *Groups nest, and the path grows:* `a/b/keep`. A use inside a group is wired as its own list
  names it. Groups may nest thousands deep. A group that uses the next one twice doubles the
  nodes at each depth, so ten such depths give over a thousand nodes.
  #example("core/check/unfold.rs", "a_chain_of_thousands_of_nested_groups_is_checked_without_a_crash")
- *A group that uses itself makes the use that closes the circle faulty,* directly or through
  other groups, with the circle as its reason: "`export` uses `inner`, which uses `export`".
  Nothing is put under that use, and a wire to it stays as it is written.
  #example("core/check/unfold/refused.rs", "the_use_that_closes_a_circle_of_groups_is_faulty")
- *A use with more wires than its group has `input` nodes is faulty,* and still unfolded:
  "`export` takes 1 input, and 2 are given". A `null` counts. The count is found before a circle.
- *A wire whose node has a `/` names no node,* even where it reads as a path of the pipeline,
  and its reader is faulty: "reads 'left/written/frame', and there is no node 'left/written'".
  Inside a group it is not put under the path. On a use, the `input` node that would read it is
  the reader.
- *The faults of unfolding are at stage `Graph`.*
- *The nodes under a faulty use are still checked,* each with its own faults.
- *A mistake in a group shows once for each use,* by path, and is no fault of the use.
  #example("core/check/unfold/refused.rs", "a_mistake_in_a_group_shows_once_for_each_use_by_path")

=== Reading the args

Reading takes the nodes in the unfolded order, so a use comes before the nodes under it. It
resolves the names in each node's args, with the holes that its own `with` fills and else those
its use gives, and reads them into the block through the registry. The pipeline keeps the args
and the block of each node, with the files the block reads and writes.

- *A node is read with every name resolved:* its `args` are the resolved JSON. `block` returns
  what they read into, with the files it reads and writes, for a node that is not faulty.
  #example("core/check/read.rs", "a_node_is_read_with_every_name_resolved_and_keeps_its_args_and_block")
- *A fault of the args is at stage `Args`, at the arg it is about:* a name that does not resolve,
  a hole that nothing gives, a key the schema does not list, a value of the wrong kind, deep in a
  list or not. A refusal of `valid` is at the arg the block names, if it names one.
  #example("core/check/read.rs", "each_way_a_node_is_faulty_alone_points_at_its_arg")
- *Some faults of a node alone point at no arg:* an entry of the `with` that no hole reads, "`more`
  takes no `tax`"; a panic in block code, at stage `Panic`; and a target or a source refused by
  itself, "the target `../x` has a `..`, and must be a relative path in the output directory",
  whose rules are in "Files written and read".
  #example("core/check/read.rs", "a_node_is_faulty_at_no_arg_for_an_extra_entry_or_a_panic")
- *A fault inside what a name put in is shown at the name,* which is the arg a person can edit:
  at `/columns`, where `@table` or `$c` stands, and not at `/columns/n/0`.
  #example("core/check/read.rs", "a_fault_inside_what_a_name_puts_in_is_shown_at_the_name")
- *A node keeps its args once they resolve, even if its block refuses them.* A node whose names do
  not resolve has none. A block that the registry does not know is not read; the graph says so.
- *Each path is read once, so each use gives the nodes under it its own `with`.* Each entry is
  resolved where the use is. The args of a use are what it gives each hole, then each default it
  leaves out where its group is not faulty, if every entry resolves; a use whose `with` does not
  resolve has none.
  #example("core/check/read/uses.rs", "a_use_gives_the_nodes_under_it_its_with_and_each_use_its_own")
- *A hole passed on through a use inside a group is filled from the use above:* `o/e/s` reads the
  `file` that `o` gives, which `e` passes on as `path`.
- *A use has the first of its faults, in this order:* args of its own, at the empty pointer, "a use
  has no args: what it gives stands in `with`"; a faulty group, "`named`: no value is called
  'gone'"; then what `gives` finds: a hole that is not given, an entry no hole takes, an entry that
  does not resolve. A `$arg` in the `with` of a use at the top of the file is no hole of anything:
  "`$path`: `$p` is a hole, and stands in no function or group". These name no arg. The nodes under
  a refused use are still read one by one, and a node that the fault is not about stays sound.
  #example("core/check/read/uses.rs", "each_way_a_use_is_refused_and_a_use_has_the_first_of_its_faults")
- *A node under a use is refused at its hole, with the use:* "`$path` is not given by `open`",
  "`$path`: what `gone` gives is faulty". What a use gives is judged at its place, so the use is
  sound and the node fails there: "`$path`, given by `kind`, is no text, which `path` takes".
- *A fault under a use names the node by its path:* "`left/x` takes no `tax`".
  #example("core/check/read/uses.rs", "a_fault_under_a_use_names_the_node_by_its_path")

=== The holes of a group

The holes of every group are typed once, whether a node uses the group or not. `holes` returns
them as the schema of an object, as `names::holes` does for a function: one property for each
hole, in the order the holes first appear, all required but those with a default (see
"Defaults"). `holes` answers for groups only; the
holes of a function are asked of `names::holes`.

- *A hole takes the schema of its place in the args of the block it is in,* found by walking the
  block's schema in the registry's `$defs`: text for the `path` of a scan, Polars' `Expr` for a
  predicate. *A hole in an entry of a map takes the schema of its entries.* *A hole passed on to a
  use, or to a hole of the node's own args, takes the schema of the hole it fills.* *A hole in
  places of one kind with different schemas takes them all,* as an `allOf`. *A hole in a kernel's
  call takes an expression as an input, and the kwarg's schema, cut out on its own.*
  #example("core/check/read/holes.rs", "a_hole_of_a_group_takes_the_schema_of_its_place_in_a_block")
  #example("core/kernels/groups.rs", "an_input_and_a_kwarg_may_be_holes_of_a_group_typed_by_the_kernels_schema")
- *A hole in places of different kinds is refused, whichever comes first,* at the second place:
  "`$x` stands where text is taken, and where an expression". This holds across the nodes of the
  group, and for what a use in it gives.
- *A group is checked alone, and its fault points into the group.* A name that does not resolve
  is refused at its place, `/nodes/0/args/path`. A use in the group is refused at `/nodes/0` when
  it leaves out a hole that has no default, gives one its group does not take, closes a circle, or
  uses a faulty group, whose reason then follows its name: "`named`: no value is called 'gone'".
  The fault is at stage `Args` and names no node.
  #example("core/check/read/holes.rs", "a_group_is_checked_alone_with_a_pointer_into_the_group")
- *A faulty group asks for no hole,* and its use says why: "`named`: no value is called 'gone'",
  even where its `with` gives what the group would not take. So the uses above a circle of groups
  are faulty at their args.
  #example("core/check/read/holes.rs", "a_faulty_group_asks_for_no_hole_and_its_use_says_why")

=== Defaults

A group may give some of its holes a default, in `defaults` beside its `nodes`, by the name of
the hole. A default is the value a hole has when a use leaves it out.

```json
"groups": { "few": {
  "defaults": { "path": "in.csv", "keep": { "Column": "n" } },
  "nodes": [ … { "$arg": "path" } … { "$arg": "keep" } … ]
} }
```

- *A use may leave out a hole that has a default, and the default fills it as if the use had
  written it.* A hole without a default must still be given. One group may be used once with the
  hole given and once without it.
  #example("core/check/read/defaults.rs", "a_use_may_leave_out_a_hole_with_a_default_and_the_default_fills_it", "a_hole_without_a_default_must_still_be_given")
- *A use that gives `null` gives `null`,* not the default. *A reference that a use gives wins over
  the default,* and is resolved as any reference is.
  #example("core/check/read/defaults.rs", "a_use_that_gives_null_gives_null_and_not_the_default", "a_reference_the_use_gives_wins_over_the_default_and_is_resolved")
- *The args of a use show every hole it fills:* what its `with` gives, in its order, then each
  default it leaves out, in the order of `defaults`.
  #example("core/check/read/defaults.rs", "the_args_of_a_use_show_what_it_gives_and_then_each_default_it_leaves_out")
- *A default is plain JSON of the kind its hole takes.* An object with a `$value`, `$expr`,
  `$arg` or `$kernel` key anywhere in it is refused, so a default means the same in every file.
  Its kind is checked as a call of a function is (see "Schemas"): an expression Polars reads,
  text, a number, true or false, or a list; `null` where every place of the hole takes `null`;
  anything where the hole's schema says nothing, such as a map or a literal.
  #example("core/check/read/defaults/holes.rs", "a_default_of_null_is_taken_where_every_place_of_the_hole_takes_null_and_refused_where_one_does_not")
  #example("core/check/read/defaults.rs", "a_default_may_be_an_object_where_the_hole_takes_one")
- *A default of the right kind but wrong inside, such as `["a"]` for a list of whole numbers, is
  seen only at a use that leaves the hole out,* by the node under it that reads the default, as any
  mistake in a group is. The group, `holes` and a use that gives the hole say nothing of it.
  #example("core/check/read/defaults/refused.rs", "a_default_wrong_inside_is_seen_only_at_a_use_that_leaves_the_hole_out")
- *A default reaches only its own group's holes.* A use inside a group that leaves out a hole gets
  that hole's default. A hole that a group passes on to an inner use, as `{"path": {"$arg":
  "file"}}` in the use's `with`, has a default only if the outer group gives `file` one: the inner
  default is not inherited.
  #example("core/check/read/defaults/nested.rs", "a_use_inside_a_group_that_leaves_out_a_hole_with_a_default_gets_the_default", "a_default_fills_a_hole_that_only_an_inner_use_passes_on", "a_hole_passed_on_to_an_inner_use_does_not_take_the_inner_default")
- *`holes` shows each default as JSON Schema's own `default`,* and only the holes without one are
  `required`. A hole whose schema is `true` is shown as `{"default": …}`; one whose schema is
  `false` takes no default at all.
  #example("core/check/read/defaults/holes.rs", "the_holes_of_a_group_show_each_default_and_require_only_the_holes_without_one", "a_hole_whose_schema_is_true_shows_its_default_alone_and_one_whose_schema_is_false_takes_none")
- *A wrong default is a fault of its group,* checked once the holes are typed: at stage `Args`,
  pointing at the default in the group, `/defaults/<hole>`, and shown at every use after the
  group's name, "`few`: …", as for any faulty group. Each default is checked alone, in the file's
  order, and the first wrong one is the one reported. A group with a wrong default that no node
  uses shows it only in `holes`.
  #{
    set par(justify: false)
    table(
      columns: (1.2fr, auto, 1.6fr),
      stroke: none,
      inset: (x: 6pt, y: 4pt),
      table.header[*Refused*][*At*][*The reason given*],
      [a default for a name that is no hole], [`/defaults/tax`], [#raw("`defaults` takes no `tax`")],
      [a reference key anywhere in a default], [`/defaults/one`], [#raw("`defaults`: `one` has a reference key, and a default is plain JSON")],
      [a default of the wrong kind], [`/defaults/one`], [#raw("`defaults`: `one` is the text \"two\", where a number is taken")],
    )
  }
  #example("core/check/read/defaults/refused.rs", "each_way_a_default_is_refused_is_a_fault_of_the_group_at_its_place_and_at_every_use", "a_default_that_is_no_list_is_refused_where_a_list_is_taken", "a_wrong_default_of_a_group_that_no_node_uses_is_seen_only_in_its_holes")
- *A default of a faulty group fills no use.* The nodes under the use say what they miss, "`$cols`
  is not given by `u`", so no value that `check` refused reaches a node.
  #example("core/check/read/defaults/refused.rs", "a_default_of_a_faulty_group_fills_no_use_so_nothing_refused_reaches_a_node")

=== Groups of plugins

A plugin may ship groups (@library), and a node uses one by its name, `<plugin>.<group>`, as it
uses a group of the file: `with` for its holes, no args, and wires to its `input` nodes by place.

```json
{ "id": "s", "block": "utils.sample", "inputs": ["trips/frame"], "with": { "n": 5 } }
```

The program hands the groups to the core inside the registry, with `Registry::plugin`, so `check`
takes no other argument and reads no group file. They unfold as the file's groups do, under the
use's path, and their holes and defaults are typed and filled as theirs are.

- *A node uses a group of a plugin by its name, and it unfolds as a group of the file does.* The
  use keeps the name, `utils.sample`, and the nodes under it read and are read as any.
  #example("core/check/plugins.rs", "a_node_uses_a_group_of_a_plugin_by_its_name_and_it_unfolds_as_a_group_of_the_file_does")
- *A name with a `.` is a group of a plugin and nothing else:* no block has one, and no group of
  the file. The plugin and the group names have none, by the rule of a name (@library).
- *A group of a plugin may be used inside a group of the file,* and its holes are given through the
  use above, as any. It may use groups of its own plugin and of others, always by the full name,
  so a group file reads the same wherever it is copied; and it may call any kernel of the table,
  whose refusal it then says as any node does.
  #example("core/check/plugins.rs", "a_group_of_a_plugin_is_used_inside_a_group_of_the_file_and_its_holes_are_given_through_the_use_above", "a_group_of_a_plugin_uses_another_by_its_name")
  #example("core/check/plugins/names.rs", "a_group_of_a_plugin_uses_the_groups_of_other_plugins_and_a_circle_across_them_is_a_fault")
  #example("core/check/plugins/names.rs", "a_group_of_a_plugin_calls_a_kernel_by_its_name_as_any_node_does", "a_group_of_a_plugin_calls_a_kernel_of_a_plugin_not_loaded_and_says_so_at_the_use_and_inside")
- *Inside a group of a plugin, a bare name is a block, and never a group of the file;* and it sees
  no named expression or value of the file, in its args, `enabled` or `with`: a group would
  otherwise mean something else in every file that names a `rate`. What a use gives is resolved
  where the use stands, so a file may give its own `$expr` to a hole. The file's groups are hidden
  in one place: a list inside a group of a plugin sees an empty document.
  #example("core/check/plugins/names.rs", "a_bare_name_inside_a_group_of_a_plugin_is_a_block_and_never_a_group_of_the_file", "a_group_of_a_plugin_sees_no_expression_or_value_of_the_file_and_a_use_gives_from_the_files_names", "a_group_of_a_plugin_sees_no_value_of_the_file_in_its_args_or_in_enabled")
- *A relative path in a group of a plugin is read from the pipeline file's directory,* as any
  node's of that file: the group's paths mean something else for every pipeline, and a group
  cannot ship data beside itself. A source may still be absolute or hold `..`, and a target stays
  inside the output directory.
  #example("core/check/read/directory.rs", "a_relative_path_in_a_group_of_a_plugin_starts_at_the_pipeline_files_directory_too")
- *The holes of a group of a plugin are typed under its name,* with its defaults, and `holes`
  answers for it as for a group of the file.
  #example("core/check/plugins.rs", "the_holes_of_a_group_of_a_plugin_are_typed_under_its_name_with_its_defaults")
- *A file that uses a group of a plugin saves its name only:* a document never holds a copy.
  #example("core/check/plugins.rs", "a_file_that_uses_a_group_of_a_plugin_saves_its_name_only")

Every fault of a group of a plugin that a node uses is at the use or under it, once for each use,
by path, and a fault at the use starts with the group's name. A group that no node uses shows its
fault only in `holes`.

#{
  set par(justify: false)
  table(
    columns: (1.3fr, auto, 1.7fr),
    stroke: none,
    inset: (x: 6pt, y: 4pt),
    table.header[*What is wrong*][*Where, stage*][*The reason given*],
    [no plugin of that name], [the node, `Args`], [#raw("no plugin is called `gone`")],
    [the plugin has no such group], [the node, `Args`], [#raw("the plugin `kit` has no group `gone`")],
    [two nodes of one id, or an id with a `/`], [each use, `Graph`; not unfolded], [#raw("`kit.twice`: two nodes have the id `keep`")],
    [a call of a library by its path], [each use, `Graph`; not unfolded], [#raw("`kit.ffi`: the group calls a library by its path with `FfiPlugin`, and a group may load none")],
    [a circle of groups], [the use that closes it, `Graph`], [#raw("`kit.a` uses `kit.b`, which uses `kit.a`")],
    [a faulty group: a hole of two kinds, a name it cannot see], [each use, `Args`], [#raw("`kit.both`: `$x` stands where an expression is taken, and where text")],
    [a block it names that does not exist], [the inner node, `Args`], [#raw("no block or group is called `keep`")],
  )
}

- *A missing plugin and a missing group are faults of the node that names them,* which keeps its
  wires and its place; its readers are faulty through it. With no group to unfold, the node is no
  use: its `is_use` is false. The core cannot tell a plugin not found from one refused when found:
  the caller shows the refusals beside the faults.
  #example("core/check/plugins/refused.rs", "a_missing_plugin_and_a_missing_group_are_faults_of_the_node_that_names_them_which_keeps_its_wires")
- *A group of a plugin that breaks the rules of an id, or calls a library by its path, is refused
  at each use, and nothing is put under it.* These two rules refuse a whole file; here they refuse
  the group alone, at stage `Graph`, since it belongs to no one file. The call of a library is
  looked for in the args, `enabled` and `with` of every node and in each default, as in a file.
  #example("core/check/plugins/refused.rs", "a_group_of_a_plugin_with_two_nodes_of_one_id_is_a_fault_of_each_use_and_is_not_unfolded", "a_group_of_a_plugin_that_calls_a_library_by_its_path_is_refused_at_each_use_and_not_unfolded")
- *A circle of groups of plugins, a group that uses itself, and a faulty one, are faults as for
  the file's groups.*
  #example("core/check/plugins/refused.rs", "a_circle_of_groups_of_plugins_makes_the_use_that_closes_it_faulty", "a_group_of_a_plugin_that_uses_itself_is_a_fault_of_the_use_and_of_the_node_that_uses_it", "a_mistake_inside_a_group_of_a_plugin_is_a_fault_of_each_use_after_the_groups_name")

=== The graph

The graph asks the registry for the ports of each block: the names of its inputs and outputs. A
use has none of its own.

- *A node whose block is neither a block nor a group is faulty at stage `Args`,* and the rest is
  still checked: "no block or group is called `nothing`". Where the name is an expression or a
  value, the reason says so: "…: it is an expression". A name with a `.` reads "no plugin is
  called `gone`" or "the plugin `kit` has no group `gone`". The node keeps its wires and its place.
  Its own wires and the wires to it are not judged.
  #example("core/check/graph.rs", "a_node_whose_block_is_neither_a_block_nor_a_group_is_faulty_and_keeps_its_wire_and_its_place")
- *A node comes after the nodes it reads.* Among the nodes free to come, the one earlier in the
  unfolded list comes first, so the order is the file's wherever the wires allow it. A wire that
  names no node is no read.
  #example("core/check/graph/order.rs", "a_node_comes_after_what_it_reads_else_in_the_order_of_the_file")
- *The nodes on a loop, and those below one, come last.* Each node on a loop is faulty: "`x` is on
  a loop".
  #example("core/check/graph/order.rs", "a_loop_of_three_nodes_is_found_whatever_their_order_in_the_file")
- *A node with more wires than its block has inputs is faulty:* "`filter` takes 1 input, and 2 are
  given". A `null` counts.
- *A wire to a node or an output that is not there is a fault of its reader:* "reads 'gone/frame',
  and there is no node 'gone'", "reads 'a/kept', and `scan` gives no output 'kept'", and for a
  use, "`open` gives no `kept`". A wire to a use with a fault of unfolding or of reading is not
  judged; spreading makes its reader faulty.
  #example("core/check/graph.rs", "a_wire_to_a_node_or_output_not_there_is_a_fault_of_its_reader")
- *A short list of inputs is no fault here,* nor an `input` node that its use does not wire. The
  pipeline keeps the inputs of a block's node as many as the file writes, with `None` for one
  that is not wired or leads to no node; an `input` node holds the wire of its use, and a use
  holds none. The graph keeps the first input of each node that is not wired, for spreading to
  name.

=== Files written and read

The targets step compares the files of the nodes that are sound so far: with no fault of an
earlier step, every input wired, and every node they read sound. One function, `spread`, says
which nodes those are, and it runs again before the columns, with the clashes, to make each node
sound, incomplete or faulty.

#snip("../polaroid_core/src/check/spread.rs", item("spread", body: false))

*Paths are compared as text, without the file system.* A path is split into names at `/` and at
`\`, on every platform, empty names and `.` are dropped, and names are compared without case. A
clash is a fault at stage `Args` that points at no arg.

- *A target must be a relative path inside the output directory.* An absolute path, a `..` anywhere,
  a `:` anywhere, and a target that names nothing are refused, whichever way the block writes. A
  `:` is how a drive (`C:\x.csv`), a scheme (`s3://`) and a hidden stream of a file on Windows
  (`x.csv:hidden`) are written, and no target needs one. The fault is at stage `Args`, at no arg,
  and says what is wrong: "the target `C:\x.csv` has a `:`, and must be a relative path in the
  output directory".
  #example("core/check/targets.rs", "a_target_must_be_a_relative_path_inside_the_output_directory")
- *A source with a scheme is refused: a block reads files on this machine only.* Polars is built
  here with its readers over HTTP and of cloud storage, and a block that reads files asks Polars for
  the columns of its file at the check, so a file someone sent could make the reader's machine send
  a request to any host it names, and for `s3://` one signed with the reader's credentials. So a
  path a block reads that Polars would read as a URL is refused when the node is read, at stage
  `Args` and no arg, before Polars is asked for anything, by the path as written: one with a `://`
  anywhere, or one that begins with `file:`, which Polars reads as a file URL with no `//`. "the
  source `s3://bucket/x.csv` names a scheme, and a block reads files on this machine only". The node
  is faulty, so its columns are never asked, and each node that reads it is faulty at stage `Graph`.
  A drive or another `:` alone, as in `C:\data\x.csv` or `F:\files\x.csv`, is no scheme: it has no
  `://` and does not begin with `file:`. *An empty source is refused too,* "the source is empty, and
  must name a file, a directory or a glob", since an empty source names nothing; a `.` is a choice
  someone wrote, and reads the whole pipeline's directory.
  #example("core/check/targets/local.rs", "a_source_with_a_scheme_is_refused_at_reading_and_a_node_that_reads_it_is_faulty")
  #example("core/check/read/directory.rs", "the_rules_that_read_a_path_as_text_judge_it_as_written")
- *A target inside polaroid's own directory is refused:* one whose first name is `.polaroid_run`,
  without case. The name is the core's `POLAROID_DIRECTORY`, which the runner uses for its own
  directory: "the
  target `.Polaroid_Run/lock` is inside `.polaroid_run`, polaroid's own directory".
  #example("core/check/targets.rs", "a_target_inside_polaroids_own_directory_is_refused")
- *The output directory must be a relative path in the pipeline's directory,* by the rule of a
  target: "`directory`: `../out` has a `..`, and must be a relative path in the pipeline's
  directory". One whose first name is `.polaroid_run` is refused too. It may be several names deep,
  `runs/may`. The fault is of the file, so the pipeline tells no output directory, and its nodes are
  still checked.
  #example("core/check/directory.rs", "an_output_directory_must_be_a_relative_path_in_the_pipelines_directory")
- *Two targets that differ only in case, a `.` or a doubled separator are one,* even where the
  file system tells them apart. Both writers are faulty, and each names the other: "its target
  `rows/x` and the target `ROWS\x` of `two` clash". Inside a group the faulty node is the inner
  one, by path, so one group used twice with one target makes both inner writers faulty.
  #example("core/check/targets.rs", "two_targets_that_differ_only_in_case_a_dot_or_a_doubled_separator_are_one")
- *A directory target and a target inside it clash,* since the run replaces the directory whole.
  #example("core/check/targets.rs", "a_directory_target_and_a_target_inside_it_clash")
- *A source in the output directory and the writer of what it reads are both faulty.* A source is in
  the output directory when it is relative and its names begin with those of the output directory,
  without case and after any leading `.`; the rest of its names are compared with each target. So a
  node may not read a file another writes, a file in a directory another writes, nor a directory
  another writes into, and no block adds to its own file: "reads `out/rows.csv`, which `save` writes
  as `rows.csv`", and "its target `rows.csv` is read by `file` as `out/rows.csv`".
  #example("core/check/targets/sources.rs", "a_source_in_the_output_directory_and_its_writer_are_both_faulty")
  With `"directory": "results/day"`, `Results/Day/rows.csv` is compared and `out/rows.csv` is not. A
  wrong output directory compares no source.
  #example("core/check/directory.rs", "a_source_in_the_named_output_directory_is_compared_and_one_in_out_or_above_it_is_not")
- *Any other source is not compared,* so reading `data/rows.csv` and writing `data/rows.csv` is
  fine: the target is `out/data/rows.csv`. The check therefore cannot see an absolute source that
  points into the output directory, a source that reaches it through `..` or a link, nor an output
  directory a program opened elsewhere. The runner compares the real paths before it writes
  anything.
  #example("core/check/targets/sources.rs", "a_source_outside_the_output_directory_by_its_text_is_not_compared")
- *A name of a pattern stands for every name it matches,* where the block reads the path as a
  glob, as the `glob` crate matches one name: `*`, `?` and a class such as `[!5-9]`. A name `**`
  stands for any names after it. A path the block reads as plain text is compared by its names as
  written, `[` and `*` included. Both paths are taken from the same directory, so `out/*.csv`
  clashes with the target `Rows.CSV` and not with `day/rows.csv`. A name that is no glob, such as
  `[ab`, is compared as written.
  #example("core/check/targets/sources.rs", "a_name_of_a_pattern_stands_for_every_name_it_matches_from_the_same_directory")
  #example("core/check/targets/sources.rs", "a_name_that_is_no_glob_is_compared_as_written")
- *The rule of a target and the comparison are public,* as `relative`, which returns the names of
  a path as written or says what is wrong, and `overlaps`. So the runner walks the same names and
  compares real paths by the same rules.
- *A writer that is faulty, not wired, or that reads such a node is left out.*
  #example("core/check/targets.rs", "a_writer_that_is_faulty_or_not_wired_or_reads_such_a_node_is_left_out")
- *Both clashes are judged among the nodes that were sound before either.* So a node that one
  clash makes faulty still makes the other node of a second clash faulty, and a node in two
  clashes shows that of a source first.
  #example("core/check/targets/sources.rs", "both_clashes_are_judged_among_the_nodes_that_were_sound_before_either")

=== Columns

The last step finds the columns of every frame. It takes the nodes in order and plans each sound
node one step at a time: *`plan` is called on empty frames that have the columns found for its
inputs, and Polars is asked for the columns of each output of that one step.* So a check reads no
rows of any input, and its stack does not grow with the length of a chain.

- *A check reads no rows of its inputs.* A block that collects its input in `plan` gets no rows.
  The test counts the rows with a block of its own, so it needs no data file.
  #example("core/check/columns.rs", "a_check_reads_no_rows_of_its_inputs")
- *A refusal of `plan` is a fault at stage `Plan`,* at the arg the block names.
  #example("core/check/columns.rs", "a_refusal_of_plan_is_a_fault_at_stage_plan_at_its_arg")
- *A frame whose columns Polars cannot tell is a fault at stage `Columns`:* "Polars cannot tell
  its columns: " and the first paragraph of Polars' message.
- *A fault of the columns is at the expression that reads a column the frame lacks,* the first of
  them, as the args are stored. A node of several inputs says no place here: its block knows which
  input an expression reads. An expression behind a name has no place in the args of the node.
  #example("core/check/columns.rs", "a_fault_of_the_columns_is_at_the_expression_that_reads_a_column_the_frame_lacks")
- *A panic in `plan`, or in Polars while it finds the columns, is a fault at stage `Panic`.*
- *A long chain is checked one step at a time,* five thousand nodes on a test's small stack.
- *A block may read the header of a file it names,* as Polars does for a CSV file when it is
  asked for the columns. A block that gives Polars its columns, as the tests' `scan` does, is
  checked without its file.

What a node reads decides what happens to it before it is planned. Spreading takes the nodes in
order, and the first of these that holds is what the node gets:

+ *A node that reads a faulty node is faulty,* at stage `Graph`: "reads 'bad/frame', which is
  faulty", whether the node above was found faulty before it was planned or while its columns
  were found. Of several such reads, the first in the order of its inputs is named, on purpose.
  #example("core/check/columns.rs", "a_node_that_reads_a_faulty_node_is_faulty_and_names_the_first_such_read")
+ *A node with an input that is not wired is incomplete,* and so is a node that reads an
  incomplete node: "input 'right' is not wired", "waits for 'half', whose input 'right' is not
  wired". However far below the gap a node lies, it names the node that has it.
  *Incomplete is no fault.* An input not wired is not wrong, only not done, so `faults` leaves the
  node out. Its state holds the reason, as a fault at stage `Graph` that names the node. A short
  list of inputs is not wired at its end, and an `input` node at the top of a file, or whose use
  has no wire for it, is incomplete.
  #example("core/check/columns/incomplete.rs", "an_input_not_wired_makes_its_node_and_its_readers_incomplete_and_not_faulty")

A node with a fault of its own is faulty whatever it reads, and a faulty read comes before an
input that is not wired. *An `output` node left open is incomplete, and its sibling that a node
reads stays sound,* so one open output of a group stops only its own readers.

#example("core/check/columns/incomplete.rs", "an_output_node_left_open_is_incomplete_and_a_sibling_that_is_read_stays_sound")

=== A node that is not enabled

A node is enabled unless its `enabled` says otherwise. *A node that is not enabled hands its first
input on as its one output, unchanged,* and its block is skipped. A group has no other way to
leave a step out, so an `enabled` that a hole sets lets each use of the group decide whether the
step runs. One sentence governs the rest: *`enabled` changes what a node does, never what is
checked about it.*

- *`enabled` is `true`, `false`, or a name that resolves to one,* such as `{"$value": "live"}`. In
  a group it may be a hole that each use gives through `with`, and *a hole in `enabled` takes true
  or false:* `holes` types it as `{"type": "boolean"}`.
  #example("core/enabled.rs", "a_use_gives_enabled_through_a_hole_that_takes_true_or_false")
- *A step of a group runs unless a use says otherwise* when its `enabled` is a hole with the
  default `true`: a use that leaves the hole out runs the step, and one that gives `false` skips it.
  #example("core/enabled.rs", "a_step_of_a_group_is_switched_off_through_an_enabled_hole_whose_default_is_true")
- *`enabled` is `true` when the file has none, and `true` is not written when the file is saved.*
  #example("core/enabled.rs", "enabled_is_true_unless_the_file_says_otherwise_and_true_is_not_written")
- *`enabled` resolves as an arg does, and must be true or false.* Anything else is a fault of the
  node at stage `Args` that points at no arg, and its reason begins with `enabled`: "`enabled` is
  the number 1, where true or false is taken", "`enabled`: no value is called 'gone'".
  #example("core/enabled/refused.rs", "an_enabled_that_is_not_true_or_false_is_a_fault_of_the_node_at_no_arg")
- *The block's `plan` of a node that is not enabled is never called,* neither by `check` nor by
  `plans`, so a `plan` that would refuse or panic does no harm. The columns of its output are
  those of its first input, and its plan is the plan of that input.
  #example("core/enabled.rs", "a_node_that_is_not_enabled_hands_its_first_input_on_and_its_plan_is_never_called")
- *A node that is not enabled writes nothing.* It is not in `writes`, and it takes no part in the
  clashes of files, neither with its target nor with the files it reads.
  #example("core/enabled.rs", "a_writer_that_is_not_enabled_writes_nothing_and_clashes_with_no_one")
- *A node with no input or more than one output must be enabled, and so must a use of a group.*
  On any of them an `enabled` that is not `true` is a fault, whatever it resolves to: "`enabled`:
  `scan` has no input to pass on", "`enabled`: `split` has 2 outputs, and a node that is not
  enabled has one", "`enabled`: a use of a group is always enabled".
  #example("core/enabled/refused.rs", "a_node_with_no_input_or_more_than_one_output_must_be_enabled")
- *Everything else is checked as if the node ran:* its args are read and judged, every input must
  be wired, and the wires, loops, spreading and the order are as always. So turning a node on or
  off never uncovers a fault in the args. `enabled` in `Checked` is false only when the switch
  resolved to false, and a node that is not enabled with nothing else wrong is `Sound`.
  #example("core/enabled/refused.rs", "a_node_that_is_not_enabled_is_checked_as_if_it_ran")

== Asking a pipeline

`check` keeps the columns of every frame of a sound node, and the block of every node that is not
faulty. The rest is asked of the pipeline and built when asked. Nothing is remembered from one
question to the next.

#snip(
  "../polaroid_core/src/pipeline/plan.rs",
  item("columns", body: false),
  item("plans", body: false),
  item("writes", body: false),
  item("writers", body: false),
)
#snip("../polaroid_core/src/pipeline.rs", item("given", body: false))
#snip(
  "../polaroid_core/src/pipeline/walk.rs",
  item("upstream", body: false),
  item("downstream", body: false),
)

- *`columns` returns what `check` found,* and plans nothing again.
- *A frame without columns returns the fault that says why:* the fault of a faulty node, the
  reason of an incomplete one, "there is no node 'nope'", or "`split` gives no output 'third'".
  The last two are at stage `Graph` and name the node of the frame. A faulty or incomplete node
  returns its own fault for any output asked, even one it does not give, on purpose. *A frame in
  `keep` that no node gives is refused when it is asked for,* such as an output of a use that
  its group does not give.
  #example("core/pipeline/plan.rs", "a_frame_without_columns_returns_the_fault_that_says_why")
- *An output of a use is the frame of its `output` node:* asking for `left/written` is asking for
  `left/written/frame`. A node of the group that is no `output` node is no output of the use.
  `led` returns a frame as the pipeline names it, so a caller can walk up from it.
- *`plans` builds the real plans of the frames asked, one result for each, in the order asked.*
  It calls `plan` of each node above them, upstream first, on the real plans of what it reads and
  the columns that `check` found. A frame without columns has no plan either, and returns the same
  fault.
  #example("core/pipeline/plan.rs", "plans_are_built_when_asked_from_the_plans_of_what_they_read")
- *Within one call each block's `plan` is called once,* so the frames asked that share a node
  above them are built on the same plan of it, which lets Polars compute that part once when they
  are collected together. A block with two outputs, and each node of a diamond, is planned once.
  #example("core/pipeline/once.rs", "a_node_above_several_frames_asked_at_once_is_planned_once")
- *A refusal or a panic of `plan` while the plans are built is the fault of its node,* at stage
  `Plan` or `Panic`, and it is the result of every frame asked that reads that node, and of no
  other. The block sees the columns it saw in `check`, so only a block whose plan depends on more
  than its columns can refuse here.
  #example("core/pipeline/once.rs", "a_refusal_or_a_panic_of_plan_is_the_fault_of_each_frame_that_reads_it")
- *No file is read until a plan is collected.* `plans` only builds, and Polars reads when the
  caller collects.
  #example("core/pipeline/plan.rs", "a_plan_reads_no_file_until_it_is_collected")
- *The nodes above the frames are planned in the order of the pipeline,* in a loop and not by
  recursion. A chain of five thousand nodes is planned and collected on a test's small stack.
- *`writes` returns every sound node that writes, in order,* as a `Writing`: the frame it writes,
  which is its one output, its target, and how it writes:
  `Writes::Sink` with its format, `Writes::Write` or `Writes::WriteFiles`. A faulty or incomplete
  writer is not there: a runner reads `faults` for the faulty ones, and an incomplete one is
  waiting for a wire. One that is not enabled writes nothing.
  #example("core/pipeline/plan.rs", "the_writes_are_the_sound_nodes_that_write_in_order")
- *A Run has every writer of a sound file, or the first fault of one that is not:* `writers` returns
  the nodes that write, or that fault, whichever of the writers are sound. An incomplete writer is
  left out. The command line and the window both ask it, so neither writes a file that the other
  refuses.
  #example("core/pipeline/plan.rs", "a_run_has_every_writer_of_a_sound_file_or_the_first_fault_of_one_that_is_not")
- *A pipeline given more args of a node reads its block again into a new pipeline, and is left
  as it was.* A caller that asks one node for the same once more in another way, as a window asks
  a plot for another view, sets the args that say so and plans by the pipeline returned. No name
  is resolved, no column is found, and no path or clash of files is judged again, so the args must
  leave the columns and the files of the node as they are: a target or a source they change is
  taken as it is, and `writes` returns the new target. A block that refuses them, and a node that
  holds no block, give none.
  #example("core/pipeline/plan.rs", "a_pipeline_given_more_args_of_a_node_reads_its_block_again_and_is_left_as_it_was")
- *`plans_with` is `plans` with the rows a caller kept:* see "Kept frames" below. `plans` is
  `plans_with` with no kept rows, so both take one path.
- *A node reads only what the graph reads.* `inputs` has `None` for an input that is not wired,
  and for a wire that leads to no node, whose fault says which. So the walks follow only real
  reads.
- *`upstream` returns the ids it is given and every node they read, however far up. `downstream`
  returns them and every node that reads them, however far down.* Both follow the wires across a
  use, through its `input` and `output` nodes, and ask nothing of a node's state. A use reads
  nothing, and an id that is no node is left out.
  #example("core/pipeline/walk.rs", "up_and_down_stream_hold_the_ids_given_and_cross_a_use")

=== Kept frames

A *kept frame* is a frame the file names in its field `keep`. Its rows are computed once, whole, and
everything that reads it is planned from those rows. This is the only kind of keeping: the file
names the kept frames, a run keeps them while it runs, and the editor's session keeps the same
frames between edits while nothing above them changes (@session). Nothing else stands in for
a plan, not the frames of open cards either. The core collects nothing and keeps nothing, so *its
interface is the whole model: "plan these frames, from these kept rows"*, which is `plans_with`.
*`plans_with` does not read `keep`:* it plans from the rows it is given in `kept`, whatever frames
they are for. A run gives it the rows of the file's kept frames and nothing else, and so does the
session; the tests below give it rows of other frames too. A run keeps only the kept frames above
its frames wanted and its writers, level by level (@run, "Kept frames first").

A *stop* leaves parts out. The editor keeps it in a node's `ui` (@gui-run), and asks nothing of
a stopped node or of a node that reads one: it is not previewed and not written. It adds nothing
to the core, which already
plans only what lies above the frames it is asked for.

#snip("../polaroid_core/src/pipeline/plan.rs", item("plans_with", body: false))
#snip("../polaroid_core/src/pipeline/walk.rs", item("levels", body: false))

- *`plans_with` reads each frame of `kept` from its rows, and plans nothing above it.* The rows
  are the plan, as `DataFrame::lazy` makes it, so a block above a kept frame is not asked for its
  plan, and a scan that lists its files lists none. Only the kept frame is read so: another
  output of its node is planned from its block. A kept frame that is asked is returned as its rows.
  The keys of `kept` are frames as the pipeline names them, as `led` returns them and `levels`
  gives them: a use's output written `left/written` matches nothing.
  #example("core/pipeline/kept.rs", "a_kept_frame_is_read_from_its_rows_and_nothing_above_it_is_planned")
- *Rows given for a frame that nothing asked reads are ignored,* and so are rows under a name that
  is no frame.
  #example("core/pipeline/kept.rs", "rows_given_for_a_frame_that_nothing_asked_reads_or_for_no_frame_are_ignored")
- *Kept rows whose columns are not those `check` found are refused,* at stage `Columns` with the
  node of the frame, as the result of every frame asked that reads them. The names, their order
  and their types must be the same, as Polars' own `ensure_matching_schema` compares them, and
  its words, the kept rows first, end the reason: "the rows kept for 'rows/frame' differ from the
  check's, the kept rows first: schema names differ at index 0: n != a". A reader below would
  otherwise compute on other columns without a word: a type changes what an expression computes,
  and the order changes what `all()` and a position select.
  #example("core/pipeline/kept.rs", "kept_rows_whose_columns_are_not_those_check_found_are_refused")
- *`levels` returns the kept frames above the frames asked, in the order to collect them:* each in
  a later level than every kept frame above it, and as early as that allows. A level is one
  collect of the kept frames whose inputs are ready. A caller collects one level at a time, keeps
  its rows, and plans the next level and at last the frames asked with
  `plans_with`. Within a level the frames come in the order of the pipeline, and the outputs of
  one node in the order of `keep`.
  #example("core/pipeline/levels.rs", "a_chain_of_three_kept_frames_is_three_levels", "two_kept_frames_side_by_side_are_one_level", "a_frame_read_by_two_kept_frames_on_different_levels_comes_before_both")
- *`levels` leaves out the frames of `kept` and every kept frame read only through them,* as
  `plans_with` plans nothing above a kept frame: it walks up from the frames asked that `kept`
  has no rows for, and stops at those it has. A kept frame that something below reads past the
  rows given is still in a level. A frame given counts as no level, so a kept frame that reads
  only frames given is in the first level. A caller that already has some kept rows collects
  nothing that is read only through them.
  #example("core/pipeline/levels.rs", "a_kept_frame_given_as_rows_and_those_read_only_through_it_are_in_no_level", "a_kept_frame_read_past_the_rows_given_is_still_in_a_level", "a_kept_frame_that_reads_only_rows_given_is_in_the_first_level")
- *A kept frame is in a level only when it is asked or something above a frame asked reads it.*
  The unread second output of a node above is not collected, and a file with no kept frame
  above the frames asked gives no level, so a caller runs as it would without them.
  #example("core/pipeline/levels.rs", "a_kept_frame_above_no_frame_asked_is_in_no_level", "a_kept_output_that_nothing_reads_is_in_no_level_though_its_node_is_above", "a_kept_frame_that_is_asked_is_in_a_level")
- *Only the file's own `keep` counts,* led as wires are, so an output of a use is the frame of
  its `output` node. A frame inside a group is kept only by making it an output of the group.
  `levels` leads the frames asked as `plans_with` does, so `left/written` is asked as
  `left/written/frame`.
  #example("core/pipeline/levels.rs", "a_kept_frame_given_by_a_use_is_the_frame_of_its_output_node", "an_output_of_a_use_asked_by_its_name_is_led_as_plans_with_leads_it")
- *A node that is not enabled reads all its wires, as it does for `plans`,* though it hands only
  the first on. So a kept frame on its second input is still in a level.
  #example("core/pipeline/levels.rs", "a_node_that_is_not_enabled_reads_all_its_wires_as_it_does_for_plans")

A kept frame is computed whole, as `collect()` computes it, and that is true for every caller:
- *It is one sample for its readers.* An unseeded `sample` or shuffle above it is taken once, and
  every reader of the kept frame sees the same rows. Without it, two readers of one `sample` can
  see two different samples in one run. *Only the readers of one kept frame are promised one
  draw.* A node that also reads above it, another output of its node or of its use, and another
  kept frame that reads the same part above them are computed from that part again whenever
  Polars computes it again: always for kept frames in two levels, which are two collects, and in
  one collect wherever Polars does not find the part common, as it does not for both outputs of a
  split kept below an unseeded draw (@run, "Kept frames first"). Keep the part they share. So
  keeping `split/train` and `split/test` of `utils.split`, below a part whose order Polars does not
  fix, can still put a row in both or in neither; keeping the part above the split cannot.
- *Nothing is pushed past it.* A filter, a slice or a choice of columns below it does not reach
  above it, so it computes every row and every column even where its readers take a few.
  A `select` above it is the way to keep fewer columns.
- *A part read around it is computed once for each collect that needs it.* A node above a kept
  frame that a reader below it also reads is computed in the kept frame's level and again in a
  later one, since Polars shares a part only within one collect, and reads its files again.
- *A cast that fails only on rows a later filter drops fails the run.* Without the kept frame
  Polars may push the filter below the cast, and the run passes.
- *It must fit in memory.* A frame too large ends the process, with no fault to give.

#note(kind: "Not in the core")[
  Running is its own crate, `polaroid_run`. It creates every target itself, collects each level
  of kept frames and then the rest in one call, and in swap mode, the default, moves the results
  into the output directory when the whole run succeeded, as the chapter "Running" says.
]
