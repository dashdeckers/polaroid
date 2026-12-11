// The chapter of pictures: how polaroid is put together, and what of it is built today.
#import "figures.typ": *

= How polaroid is put together <overview>

This chapter shows polaroid from above: its crates, the modules of its core, who knows what, its
files, the surface of the core, and the ways it is meant to be used. Each picture carries one
rule, said in the paragraph before it.

#note(kind: "Use of AI")[
  AI was used heavily throughout this project. The level of human review and vetting increases
  towards the core. While the plotting library Zink is well tested and benchmarked, the code was
  never reviewed by a human. On the other side, `polaroid_core` was carefully and meticulously
  vetted by me personally. Over time, the goal is to bring the entire codebase up to the same
  standard as the core. ]

#note(kind: "Read this first")[
  The pictures show the shape polaroid is meant to have. Its crates that check, run and draw are
  built, and so are the editor's crates that need no window: `polaroid_session` (@session),
  `polaroid_edit` but for drops (@edit), `polaroid_form` (@form), `polaroid_chain` (@chain) and
  `polaroid_work` (@work). Of the window's two, the toolkit `polaroid_iced` is being built, its
  theme, its board and its table first (@iced), and so is `polaroid_gui`, with what a file shows
  first (@gui). Today the
  core's modules `id`, `fault`, `document`, `schema`, `kernels`, `names`, `block`, `registry`,
  `pipeline` and `check` are built, with every step of `check` from the file to the columns, and a
  pipeline builds the plans of the frames asked. The crate `polaroid_run` is built too: it runs a
  checked pipeline into its output directory. The crate `polaroid_builtins` is built: its scans and
  `table`, its blocks of expressions, of two frames, of order and rows, of columns and of windows,
  `pivot`, `note`, the blocks that write a CSV or a Parquet file or a file for each row, and the
  methods of an expression (@builtins). The crate `polaroid_utils` is built: it has all seven
  kernels of polars-list-utils 2.0.0, and it is also a library that Polars loads as a plugin and
  that describes itself, through the crate `polaroid_plugin`, which is built too. So is the crate
  `polaroid_library`, which finds such plugins, decides which load, loads them, calls their kernels
  and gives the core the table of them that a pipeline file calls, and so is `polaroid_trust`,
  which knows the user directory, the plugins directories of a pipeline file and the libraries a
  person allowed. The
  command line, the program `polaroid`, is built: it checks and runs pipeline files, hands an output
  directory over, and lists and allows plugins (@cli). The editor is the same program,
  opened as `polaroid gui <file>`, and is not built. The crate `polaroid_plot` is built: its block `plot` adds a
  column of pictures (@plot). Everything else is drawn as planned, and so is a program of its own, a
  person's program with more blocks. One thing is not decided at all: which frames a plot card draws from. It
  is drawn dotted. No crate of the editor draws a plot: a card shows the picture the runner drew. Every picture takes what is built from one list in `docs_polaroid/figures.typ`, so a piece
  changes its look in every picture at once when it lands. ]

#legend

== The crates

polaroid is a handful of crates. The core has the pure function `check`, and every other crate
uses it, but `polaroid_utils`, `polaroid_plugin`, `polaroid_trust` and `polaroid_iced`: the
kernels over list columns and the boundary Polars calls them through know Polars and nothing of
the core, `polaroid_trust`, which has the rules by which a program lets a plugin load by itself,
knows neither, and nor do the editor's widgets in `polaroid_iced`. `polaroid_library`, which
finds and loads plugins, uses the core to read group files and to hand it the table of kernels,
and `polaroid_trust` to decide which plugins of a pipeline file load.
The command line and the editor are one program, `polaroid`: `polaroid gui <file>` opens the
window, and each worker of a window is the same program started again. It is decided, and not built, that it becomes a thin `main` over a function that takes a
person's own blocks. Of the editor's crates those with no window are built:
`polaroid_session` keeps frames between edits (@session), `polaroid_edit` has the edits of a
document (@edit), `polaroid_form` walks a schema and a value into the fields of a form (@form),
`polaroid_chain` reads an expression as its calls (@chain), and `polaroid_work` answers what a
window asks of a pipeline, from a child process (@work). `polaroid_iced` is the window's
toolkit, which knows of iced alone (@iced). `polaroid_gui` is being built (@gui): the window,
the cards, and the program; there is no crate for cards. The picture does not show the form,
the chain and the worker yet; the worker stands between the
editor and the session, the runner and the plugins. The arrows show what each crate uses besides
the core. *A crate uses only what
it points at*: the session knows the runner, and the editor knows its widgets, edits, the
session, the runner and the plugins; the built-in blocks and the plots reach it through the
program `polaroid`, which hands them in.

#figured(crates)

#pagebreak(weak: true)
== The line of modules in the core

The modules of the core form one line. *Each module uses only those above it*, so each can be
read knowing only the ones before. Ids are at the bottom of everything. The core only checks:
running is a crate of its own, `polaroid_run`.

#figured(module-line)

== Who knows what

Each concern of polaroid has one home. The core knows the file, names, checking and plans.
`polaroid_run` runs: it owns the output directory, creates every target itself, collects each
level of kept frames and then the rest in one call, and moves the results into the output
directory when the whole run succeeded. What lasts between two calls, the kept frames between
edits and a worker that can end a running collect, is the session's: the kept frames are built
(@session), the worker is planned. *The
core checks and gives plans, and it never runs.* A `?` marks a concern whose home is not decided.

#block(breakable: false, {
  who-knows-what
  legend
})

== The files

The trees below are read from the files themselves. The list of files comes from the `mod` lines
of `lib.rs` and `main.rs` and from the `#include` and `#import` lines of the handbook, and the
line beside each file is its own first line. *A file says what it is for in its first line*: a
file without one stops the handbook from compiling, so the trees cannot drift from the code. The
list of trees is the one part written by hand: a crate's tree is added when the crate lands.

#tree("../polaroid_core/src/", modules("../polaroid_core/src/", "lib.rs"))
#tree("../polaroid_run/src/", modules("../polaroid_run/src/", "lib.rs"))
#tree("../polaroid_builtins/src/", modules("../polaroid_builtins/src/", "lib.rs"))
#tree("../polaroid_utils/src/", modules("../polaroid_utils/src/", "lib.rs"))
#tree("../polaroid_plugin/src/", modules("../polaroid_plugin/src/", "lib.rs"))
#tree("../polaroid_library/src/", modules("../polaroid_library/src/", "lib.rs"))
#tree("../polaroid_trust/src/", modules("../polaroid_trust/src/", "lib.rs"))
#tree("../polaroid_plot/src/", modules("../polaroid_plot/src/", "lib.rs"))
#tree("../polaroid_session/src/", modules("../polaroid_session/src/", "lib.rs"))
#tree("../polaroid_edit/src/", modules("../polaroid_edit/src/", "lib.rs"))
#tree("../polaroid_form/src/", modules("../polaroid_form/src/", "lib.rs"))
#tree("../polaroid_chain/src/", modules("../polaroid_chain/src/", "lib.rs"))
#tree("../polaroid_work/src/", modules("../polaroid_work/src/", "lib.rs"))
#tree("../polaroid_iced/src/", modules("../polaroid_iced/src/", "lib.rs"))
#tree("../polaroid_gui/src/", modules("../polaroid_gui/src/", "lib.rs"))
#tree("../polaroid/src/", modules("../polaroid/src/", "main.rs"))

The tests and the handbook live together in `docs_polaroid/`. The tests in `docs_polaroid/core/` are one test
binary of the core, those in `docs_polaroid/run/` one of the runner, those in `docs_polaroid/builtins/` one of the
built-ins, which both share the core's test blocks, those in `docs_polaroid/utils/` one of the utils,
which also tests `polaroid_plugin` through the utils' library, those in `docs_polaroid/library/` one of
the library, those in `docs_polaroid/trust/` one of trust, those in `docs_polaroid/plot/` one of the block `plot`, those in `docs_polaroid/session/` one of the
session, which shares the core's and the runner's test blocks, those in `docs_polaroid/edit/`,
`docs_polaroid/form/`, `docs_polaroid/chain/`, `docs_polaroid/work/`, `docs_polaroid/iced/` and `docs_polaroid/gui/` one each of the editor's crates, and
those in `docs_polaroid/cli/` one of the command line, which runs the binary itself.
`docs_polaroid/work/worker.rs` is no test but the program the tests of a child process start. `docs_polaroid/plugin/panicking.rs`,
`docs_polaroid/plugin/another_polars.rs` and `docs_polaroid/plugin/no_rows.rs` are no tests but small kernel libraries
that those tests load, and `docs_polaroid/plugin/queries.rs` has what the tests of utils and of the library
share: the built libraries, a frame, and both engines. The handbook shows the tests as its examples.

The drawing crates, Zink, are in the same workspace: twelve crates `zink_*` at its top, with their
tests, their examples and a handbook of their own in `docs_zink/`. `polaroid_plot`
is the only crate of polaroid's that uses them.

*Everything runs from the top of the repository.* `cargo test --workspace` runs every test binary,
and `cargo test --workspace --test core keep` runs the binary of the core and its tests whose
names hold `keep`. Every build names `--workspace`, since a build of one crate alone can build
Polars a second time. The handbook compiles with
`typst compile --root . docs_polaroid/handbook.typ docs_polaroid/handbook.pdf`, and Zink's with the
same line for `docs_zink`; the PDFs are not in the repository, and an example whose test is gone
stops its handbook from compiling.

#tree("", chapters("", "handbook.typ") + modules("", "core/main.rs") + modules("", "run/main.rs") + modules("", "builtins/main.rs") + modules("", "utils/main.rs") + modules("", "library/main.rs") + modules("", "trust/main.rs") + modules("", "plot/main.rs") + modules("", "session/main.rs") + modules("", "edit/main.rs") + modules("", "form/main.rs") + modules("", "chain/main.rs") + modules("", "work/main.rs") + modules("", "iced/main.rs") + modules("", "gui/main.rs") + modules("", "cli/main.rs"))

== The surface of the core

Everything a caller may use is named in `lib.rs`, so the whole surface fits on one screen. The
main types are re-exported at the root. The working parts that other crates need, such as
`names`, `registry` and `schema`, are public modules with a small surface of their own. *What
`lib.rs` does not name is not public.* This is the surface today:

#snip("../polaroid_core/src/lib.rs", part("pub mod"))

A caller gives `check` a `Document`, a `Registry`, the `Kernels` it may call and the pipeline's
directory, where a relative path the file reads starts, and gets a `Pipeline` back. Everything else
is asked of the pipeline: its faults, the order of its nodes, a node as it was read with its
state, the columns of a frame, the plans of the frames asked, the writes, and what is up and down
stream of a node. `polaroid_run` creates every target itself, collects each level of kept frames
and then the rest in one call, and moves the results into the output directory when the whole run
succeeded, as "Running" says.

#figured(surface)

The types that exist today, with their bodies left out. A refusal is what a block returns; the
core makes a fault of it.

#snip(
  "../polaroid_core/src/fault.rs",
  item("Fault", body: false),
  item("Refusal", body: false),
  item("refused", body: false),
  item("at", body: false),
)
#snip("../polaroid_core/src/document/file.rs", item("load", body: false), item("save", body: false))

A node of a pipeline is in one of three states, and a caller asks for the plans of the frames it
wants in one call, and for the writes that can run.

#snip("../polaroid_core/src/pipeline.rs", item("State"))
#snip(
  "../polaroid_core/src/pipeline/plan.rs",
  item("plans", body: false),
  item("writes", body: false),
)

== The steps of `check`

`check` runs its steps in one order. Each step gives the next what the arrow says, and may make
faults at the stages beside it. *A step never stops the ones after it*, except a fault of the
whole file, which gives a `Pipeline` with no nodes. The registry is asked twice: for the block and
its schema when the args are read, and for the ports of each block when the wires are checked.
The args are read before the wires, so that the graph leaves alone a wire to a use with any fault.
Targets come before columns, so that a fault between two writers reaches the nodes that read them.

#figured(steps)

== The way of a refusal

A block knows its args and not its node, so it refuses with a `Refusal`: the arg it is about,
the row if it has one, and why. The core adds the stage it was refused in, and `check`, which
knows the node, adds the node. *A block never names its node.* The fault prints as
`left/keep, at /n: refused`.

#figured(refusal)

== A frame, and a group unfolded

A wire names a frame: one output of a node, written `node/output` and split at its last `/`. So
the node of a frame may be a path, and *no output of a block has a `/`*.

#align(center, frame-split)

A group is a list of nodes under a name, and a node whose block is that name uses it: that node
is a *use* of the group. `check` unfolds each use first: the nodes of the group take the use's id as
the start of their path, and each wire is rewritten under it. *After unfolding there are no groups*,
only flat nodes whose ids are paths.

#figured(unfolding)

== How polaroid is meant to be used

Four ways, one picture each. *Every one of them goes through `check`*, so a fault reads the same
on the command line, in the editor and in a program of its own.

#usage([The command line: load, the plugins that may load, check, run], by-command-line)

#usage([The editor: edit a document, check it, show faults and columns, run through the runner], by-editor)

#usage([An author of a block: a type with its args, `impl Block`, registered by name], by-block-author)

#usage([A program of its own with more blocks: its own registry, the same command line; planned, not built], by-own-program)

#legend
