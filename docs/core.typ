#import "lib.typ": *

= The core <core>

The core is one pure function. `check(document, registry)` takes a pipeline file and the blocks
it may use, and gives a `Pipeline`: a Polars plan for each frame, and a fault for each thing that
is wrong.

- *`check` is total.* Every document gives a `Pipeline`, and what is wrong in it is a fault in
  the pipeline. `check` never panics, and the same input gives the same result.
- *Nothing but the function is in the core.* It has no process, thread, lock, cache, clock,
  logging or words of an interface. Its only file access of its own is loading and saving a
  document. Polars reads the data, lazily, when a plan is collected.
- *What a caller builds on top stays out.* The editor's forms and its edits of a document,
  sessions, a child process, memory and drawing are not in the core. The built-in blocks are a
  crate of their own, which uses only the core's public surface.

The modules stand in one line. Each uses only those above it, so each can be read knowing only
the ones before.

```
id                NodeId, FrameId, Name, and the rules of an id
fault             Fault, Stage, Refusal, Pointer; a panic as a fault
document          Document, Node, Group: the file, field for field; load, save
names             what {"$expr": ..} and {"$value": ..} mean, and where they go
block             Block, Input; Sink, Target; Write
registry          Registry, Entry; one erased type for every block, and its schema
check             check(): unfold, graph, read, plan, targets
pipeline          Pipeline: what a caller may ask of it
run               collect the plans and perform the writes
```

Each rule below is held by the test of the same name in `docs/core`. The tests are the examples:
each section ends with its file of tests, as it is.

== Ids

- *A node and a frame are named apart.* A node is `split`. A frame is one output of a node:
  `split/train`. A wire and an output of the file name a frame, and a fault names a node.
- *A frame is always written in full,* also for a node with one output: `filter/frame`. So a
  block that is given a second output changes no wire that exists. A text without a `/` is no
  frame, and is refused with the reason "a frame is written `node/output`, not `split`".
- *A frame is split at its last `/`.* `left/keep/frame` is the node `left/keep` and the output
  `frame`. So no output of a block holds a `/`, and the node of a frame may be a path.
- *An id with a `/` is a path:* the id of a node under a use of a group. The use `left` and the
  node `keep` join into `left/keep`.
- *An id is refused when it is empty, holds a `/`, or is taken in its list.* Two nodes of one id
  could never be told apart, and an id with a `/` would read as a path. Of a list, the first id
  that is refused is the one named.
- *A name is refused when it is empty or taken.* Expressions, values and groups share one set of
  names, so `is_long` cannot be both an expression and a group. A name may hold a `/`.
- *An id or a name promises nothing.* Any text may be put in one. The refusals are reasons, and
  `check` makes them faults of the file.
- *`NodeId`, `FrameId` and `Name` are their own types,* so one cannot be passed for another. In a
  file each is plain text.

#tests("core/id.rs")

== Faults

- *A fault is data.* It holds the stage that found it, the node it is about, the arg of that node
  as a JSON pointer, the row of the node's frame, and why. Only the stage and the reason are
  always there.
- *The stage says who found the fault, and so what the caller can do about it.*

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

- *A refusal is what a block returns.* It knows its args and not its node. `Refusal::at(pointer,
  why)` is about one arg, and `Refusal::of(why)` about none. `?` on a Polars error gives a
  refusal about no one arg, with Polars' message as its reason.
- *The core makes a fault of a refusal* by adding the stage it was refused in, and then the node.
  The block knows neither.
- *`row` is the row of the node's own frame that was refused,* from 0. A `write` sets it in its
  refusal. Every other refusal and fault has none.
- *A `Pointer` is a JSON pointer,* as RFC 6901 writes it. `""` is the args as a whole, and a row
  of a list is named by its number: `/predicates/0`. A `/` in a key is written `~1`, and a `~` is
  written `~0`. A key joined to a pointer is given back unchanged.
- *A fault prints as one line:* its node, its arg and its row, then its reason, as in
  `left/keep, at /n, row 3: refused`. The stage is not in it. A fault about nothing prints its
  reason alone.
- *A fault is written as JSON and read back unchanged.* Each field is plain, and the stage is its
  name.
- *A panic in block code or in Polars becomes a fault at stage `Panic`,* with the panic's message
  as its reason. `caught` makes it, and like a refusal it names no node until the caller adds one.
- `Fault::new` makes a fault about no node, arg or row: a fault of the file as a whole, or a
  caller's own.

#tests("core/fault.rs")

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
    table.header[*Field*][*Holds*][*Left out*],
    [`polars`], [the version of Polars the file is for], [never],
    [`nodes`], [a list of nodes], [never. It may be empty],
    [`outputs`], [the frames a whole Run returns, each as `node/output`], [never. It may be
      empty],
    [`expressions`], [expressions by name, each as Polars writes an expression in JSON], [when
      there is none],
    [`values`], [plain JSON by name], [when there is none],
    [`groups`], [groups by name: each is a `nodes` list and nothing else], [when there is none],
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

- *A document promises nothing until it is checked.* Its fields are public and anything may be
  put in them. Reading a file fills the fields and does nothing more: every other rule of the file
  is `check`'s.
- *A field that is never left out must be there:* `polars`, `nodes` and `outputs` in the file,
  `id` and `block` in a node. A file without one is refused with "missing field `outputs`".
- *What is empty is left out when the file is written,* and `args` is always written. A node
  without args is read as having `{}`, and is written with `"args": {}`.
- *An input that is not wired is `null`,* and reads as `None`. A frame stands for every other
  input, written in full: a bare id, as older files had it, or an empty text is refused with "a
  frame is written `node/output`, not `a`".
- *Every list and map keeps its order,* `expressions`, `values`, `groups` and `with` included. So
  a file is written back as it was read.
- *An expression is stored as Polars writes it.* The core defines no format of its own for
  expressions. It adds the references of the names and nothing else.
- *`ui` is the caller's.* The editor keeps the place of each card there, and the tags of names.
  The core carries it, in the file and in each node, whatever it holds, and never reads it. A Run
  does not depend on it.
- *A group is a list of nodes kept under a name,* used as one node by a node whose `block` is that
  name.
- *Expressions, values and groups share one set of names.*

=== Loading and saving

- *`load` reads the file at a path.* What it cannot read is a fault at stage `File` that names no
  node. Its reason gives the path, the line and the column, then what is wrong:
  ```
  plant.json, line 4, column 39: unknown field `inptus`, expected one of `id`, `block`, …
  ```
- *`load` refuses*
  - JSON that does not read, a field that is missing, and a field of the wrong kind;
  - *a field that is not known,* in the file, in a node and in a group, so that a typing mistake
    is not read as nothing;
  - *a frame without its output,* where a frame stands;
  - *a key that one object holds twice,* at any depth and `ui` included, with "the key `far` is
    there twice". JSON would let the last one win, and nothing is merged. Only `load` can see
    this, as it alone reads the text: a `Value` holds each key once.
- *A file of another version of Polars is read as it is.* `check` refuses it as a whole, with a
  fault at stage `File`: "the file is for Polars 0.20.0, and this is Polars 0.55.2". No file is
  converted.
- *A file that cannot be read or written is a fault of the file:* its path, then the reason the
  system gave.
- *`save` writes the document as JSON,* indented by two spaces and ending in a newline.
- *Saving does not check.* A document that `check` would refuse is saved as it is, so no work is
  lost to a fault.
- *The file is written in place.* Nothing is written beside it and renamed over it. A save that
  stops part way leaves the file cut short, as any write that is cut off does.

#tests("core/document.rs")
