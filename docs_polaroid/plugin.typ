// The chapter of the plugin: a kernel library, the boundary Polars calls it through, and `unsafe`.
#import "figures.typ": *

= Plugin <plugin>

A *kernel library* is a library that Polars loads while a query is planned and calls while it
runs: an expression plugin, in Polars' words. Its file is a loadable library (`.so`, `.dll`,
`.dylib`) that exports a few symbols with C signatures, and nothing of it is Python. py-polars
loads the same file with `register_plugin_function`, and polaroid loads it through
`polaroid_library` (@library). The crate `polaroid_utils` is one: its kernels are a Rust library
for polaroid and, from the same crate, a library for Polars (@kernel-library).

The crate `polaroid_plugin` is the helper of every kernel library. It has the trait of a kernel
and the boundary to Polars, written once: reading the input columns, reading the kwargs, calling
the kernel, catching a panic, and handing back the result or its field. A kernel library writes
its kernels, a list of them, and one short module that passes Polars' pointers on, two functions
per kernel and two for `describe`.

- *The plugin sets no flags.* The caller sets them, from the kernel's `Kind`.
- *An error and a panic reach Polars as text,* and the text names the kernel.
- *`unsafe` lives in two places only:* the boundary of `polaroid_plugin`, and the module of
  forwarders in each kernel library.

This chapter is about Polars 0.55.2, whose plugin ABI is version 0.1. Each rule shown with an
example is pinned by a test in `docs_polaroid/utils/plugin/`, which loads the library that cargo built and
calls it through Polars, as py-polars does, but the two of the last section, which are tests of
the command line in `docs_polaroid/cli/`.

== The kernel

A kernel is a struct that implements the trait `Kernel`. Its fields are its kwargs, the arguments
of a call that are not columns. `field` returns the output's field from the inputs' fields when a
query is planned; `call` returns the output column from the input columns when it runs. `NAME` is
the name py-polars calls the kernel by, and its two symbols carry it. `Kind` says how Polars may
call the kernel. `INPUTS` names the columns it takes, in their order: polaroid refuses a call that
lacks one, with its name, and a call of too many. So a kernel takes a fixed number of inputs.

#snip("../polaroid_plugin/src/kernel.rs", item("Kind"), item("Kernel"))

*A kernel promises that its result has the type its `field` returns for the same inputs.* Polars
plans every reader of the column with that type and never compares it with the column `call`
returns, so a kernel that broke the promise would put rows of another type into a CSV file without
a word. `polaroid_plugin` keeps the promise at each call: it asks `field` again with the fields of
the input columns it was handed, and a result of another type is an error of that call, with the
kernel's name and both types: "halves returned f64 where its field says i64". So the lie fails
every reader alike, a collect, a CSV sink and a Parquet sink, and no step is added to any plan.

#snip("../polaroid_plugin/src/promised.rs", item("promised"))

- *A kernel's `call` returns exactly the type its `field` says,* so a kernel casts its result to
  that type, or builds it with that type, as the kernels of `utils` do. A type Polars infers from
  the rows is not enough: a list column built from a batch of no rows, or of nulls only, has no
  inner type until it is cast, and fails the promise on that batch.
- *The types are compared as Polars compares them,* nested types whole, a struct's field names
  included. Two categorical types are equal only with the same categories, so a kernel that passes
  an input's categories on keeps them; one that makes its own must name the same in `field`.
- *The name is not compared,* since Polars names the output after its first input (@plugin-flags).
- *A batch of no rows is checked against the promise too,* since Polars calls a kernel on one: a truthful
  kernel passes, and a lie fails there as well.
  #example("utils/plugin/promise.rs", "a_kernel_that_tells_the_truth_passes_over_a_batch_of_no_rows", "a_kernel_whose_result_is_not_of_its_fields_type_fails_naming_both_types_also_over_no_rows")
- *It costs one more call of `field` for each call of the kernel,* about 0.1 µs for `agg_lists`
  in the dev profile, where a call through the library costs about 3.4 µs: 100 000 groups of one
  row each took 345 ms before and 352 ms after, medians of seven runs, within the noise.

The crate's surface is this, and nothing else:

#snip("../polaroid_plugin/src/lib.rs", part("pub use"))

== The symbols

Polars looks a library's symbols up by name. Two belong to every library, and `polaroid_plugin`
defines them once, so every kernel library that links it exports them. Two more belong to each
kernel.

#{
  set par(justify: false)
  set text(size: 9pt)
  table(
    columns: (auto, 1fr),
    stroke: (x, y) => if y == 0 { (bottom: 0.6pt + faint) } else { (bottom: 0.3pt + faint.lighten(60%)) },
    inset: (x: 5pt, y: 4pt),
    table.header([*symbol*], [*what Polars does with it*]),
    [`_polars_plugin_get_version`], [reads the version of the ABI once for each path it loads the
      library from; a call of a library whose major is not 0 fails, and so does a field whose
      minor is not 0 or 1],
    [`_polars_plugin_get_last_error_message`], [reads the message of a call that handed back
      nothing, on the same thread, right after it],
    [`_polars_plugin_<NAME>`], [calls the kernel on the input columns, when the query runs],
    [`_polars_plugin_field_<NAME>`], [asks for the output's field, when the query is planned,
      also by `collect_schema`],
  )
}

A forwarder passes its pointers to `call` or `field` of `polaroid_plugin` and does nothing else.
These are the two of `apply_fft`:

#snip(
  "../polaroid_utils/src/exports.rs",
  item("_polars_plugin_apply_fft", attributes: true),
  item("_polars_plugin_field_apply_fft", attributes: true),
)

- *A forwarder is written by hand,* with no macro: two plain functions per kernel can be read and
  searched for. The compiler checks the types it forwards, and the test through Polars checks
  their order, which two `usize`s side by side do not show.
- *A kernel library is also a Rust library:* `polaroid_utils` is built as an `rlib` and as a
  `cdylib`, and its forwarders sit in a private module, so no Rust caller can reach them.
- *A missing symbol is a panic in Polars,* not an error, so the test reads the plugin symbols the
  library exports from its file and compares them with the kernels the library describes
  (@plugin-describe): a kernel exported but not listed fails it, and so does one listed but not
  exported. The library exports other symbols too, such as three of the JSONPath crate that the
  workspace's Polars links; Polars never looks them up.
  #example("utils/plugin/symbols.rs", "the_plugin_symbols_are_those_of_every_library_and_two_per_kernel_it_describes")
- *The library reports the ABI its boundary implements,* written in `polaroid_plugin`, not the
  version `polars-ffi` has. A Polars whose ABI moves on fails the test below, instead of calling
  the field's symbol with arguments the boundary does not take.
  #snip("../polaroid_plugin/src/abi.rs", item("VERSION"))
  #example("utils/plugin/symbols.rs", "the_library_reports_abi_0_1_which_is_the_version_of_this_polars")

== The description <plugin-describe>

A kernel library describes itself: its name, the version of Polars it was built with, each of
its kernels with its kind, the names of its inputs and the JSON schema of its kwargs, and whether
it unwinds on a panic. A caller reads the description before it calls a kernel, so it can check the
Polars version and the panics, set the flags from the kind, and check a call or build a form from
the inputs and the schema.

The description is a kernel of its own, `describe`, which every library exports beside the others.
It crosses the boundary through the same `call` and `field` as any kernel, so it adds no `unsafe`
and no symbol that Polars does not already know how to call. A library names itself and lists its
kernels once, by implementing the trait `Library`, and its two forwarders of `describe` call
`Describe<L>`:

#snip("../polaroid_plugin/src/describe.rs", item("Library"))
#snip("../polaroid_utils/src/library.rs", item("Utils"), part("impl Library for Utils"))

A caller asks for the description as for any kernel: one call of `describe` on one literal, since
Polars refuses a function with no input, flagged `RETURNS_SCALAR` and with no kwargs. It reads
one text, the description as JSON. For `utils`, shortened:

```json
{
  "name": "utils",
  "polars": "0.55.2",
  "kernels": [
    {
      "name": "agg_lists",
      "kind": "returns_scalar",
      "inputs": ["list_column"],
      "kwargs": {
        "type": "object",
        "properties": {
          "list_length": { "type": "integer", "format": "uint", "minimum": 0, … },
          "aggregation": { "$ref": "#/$defs/Aggregation", "description": "…" },
          "empty": { "$ref": "#/$defs/Empty", "description": "…" },
          "strict": { "type": "boolean", "description": "…" }
        },
        "required": ["list_length", "aggregation", "empty", "strict"],
        "title": "AggLists",
        "$defs": { "Aggregation": { "type": "string", "enum": ["sum", "mean", …] }, … },
        …
      }
    },
    { "name": "agg_slices", "kind": "elementwise", "inputs": ["value_column", "index_column"],
      "kwargs": { … } },
    …
  ],
  "unwinds": true
}
```

- *The library describes itself through Polars,* as a caller will ask: its name, the Polars of this
  workspace, and its seven kernels, of which `agg_lists` alone returns a scalar.
  #example("utils/plugin/describe.rs", "described", "the_library_describes_itself_as_utils_with_this_polars_and_seven_kernels")
- *A kernel names its inputs in their order,* as the table of @utils has them, so a caller can say
  which one a call lacks.
  #example("utils/plugin/describe.rs", "a_kernel_names_its_inputs_in_their_order")
- *The description through Polars is the one the library makes in process,* schemas and all, so
  what a caller reads is what the kernels are.
  #example("utils/plugin/describe.rs", "the_description_through_polars_is_the_one_the_library_makes_in_process")
- *The Polars version is written by `polaroid_plugin`,* from Polars' own `polars::VERSION`, in a
  library that exports `Describe<L>`, and never by its author. A library that writes `describe`
  by hand can claim any version: the example library `docs_polaroid/plugin/another_polars.rs` describes
  itself as one built with 0.54.0, through the same boundary.
  #example("utils/plugin/describe.rs", "a_library_built_with_another_polars_describes_that_version")
- *Whether the library unwinds is written by `polaroid_plugin` too,* as `cfg!(panic = "unwind")`
  when `polaroid_plugin` is compiled. That is the library's own setting: cargo gives a profile's
  `panic`, and `RUSTFLAGS`, to every crate it builds, and refuses `panic` for one package alone.
  Only a flag given to the library's crate alone, as `cargo rustc -- -C panic=abort` does, is not
  seen; the other way round, `polaroid_plugin` built to abort in a library that unwinds, does not
  build. The example library `docs_polaroid/plugin/aborting.rs` writes its `describe` by hand to say it does
  not unwind, since no library of this workspace can be built to abort without building Polars a
  second time.
- *Each schema is derived from the struct that reads a kernel's kwargs,* whole on its own with
  its own `$defs`, and the fields' one-line comments are its descriptions. An optional field is
  not required and may be null; a range is `[lo, hi]` or two values each with its bound,
  `[[lo, "open"], [hi, "closed"]]`, as `Range` reads it; no other field is allowed
  (`additionalProperties: false`), as the reading refuses one. The tests pin the schemas of
  `agg_lists` and `agg_slices` whole, and the fields of the others.
- *The schema and the reading differ in two places.* The schema is wider in one: an integer of
  JSON Schema is any number whose fraction is zero, so `16.0` passes for `list_length`, and the
  reading refuses it. It is narrower in the other: serde also reads a struct from a list by
  position, so `["sub"]` reads as the kwargs of `zip_binary`, which the schema of an object
  refuses. Refusing unknown fields does not change that, since a list has none.
  #example("utils/plugin/schemas.rs", "the_kwargs_each_kernel_reads_give_what_its_schema_requires_and_no_field_it_lacks")
- *An alias is in the schema too:* `apply_fft` reads the window `hann` as `hanning`, which the
  derive does not see, so the schema of `Window` adds it by hand.
  #example("utils/plugin/schemas.rs", "the_schema_of_apply_fft_makes_window_and_scaling_optional_and_takes_hann_as_a_window")

== Kwargs

Polars hands a plugin its kwargs as bytes it does not read. py-polars writes them as a pickle of a
dict, protocol 5, and `b""` when there are none; so the kwargs of a kernel library are a pickle,
and one library serves py-polars and polaroid. `serde-pickle` reads them into the kernel's struct.

- *Empty kwargs are an empty dict,* so a kernel that needs none reads them, and one that needs
  some names the first that is missing.
  #example("utils/plugin/refusals.rs", "no_kwargs_at_all_are_an_empty_dict_so_a_kernel_that_needs_some_is_refused")
- *Kwargs that do not decode are refused when the query is planned,* with the kernel's name and
  the field, since `field` reads them before `call` does.
  #example("utils/plugin/refusals.rs", "kwargs_that_do_not_decode_are_refused_at_plan_time_naming_the_kernel_and_the_field")
- *The bytes Python writes are read as they are,* and an int where a float is meant is read as a
  float.
  #example("utils/plugin/kwargs.rs", "kwargs_that_python_pickles_are_read_as_the_same_kernel_and_an_int_as_a_float")
- *A caller sends each Python object once.* `serde-pickle` cannot read an object that the pickle
  refers to twice when it has a string, a tuple or a list inside, and the kwargs are refused with
  "recursive structure found".
  #example("utils/plugin/kwargs.rs", "an_object_that_python_pickles_twice_is_refused_since_serde_pickle_cannot_read_it")

== Flags <plugin-flags>

The flags of a plugin call are part of the expression, not of the library: Polars takes them as
the caller wrote them and checks nothing. So the library sets none, and every caller sets them
from the kernel's `Kind`:

#snip("utils/plugin.rs", part("let flags = match kind", end: "};"))

An elementwise kernel is `ROW_SEPARABLE | LENGTH_PRESERVING`: Polars may call it on any part of
the rows, and the streaming engine calls it once for each morsel, on many threads. A kernel that
returns a scalar is `RETURNS_SCALAR`: Polars calls it once on all rows of a group, in `select`, in
`group_by().agg` and over a key.

*A wrong flag is silently wrong.* A reducing kernel flagged elementwise is split per morsel in the
streaming engine and gives one result per morsel, with no error; in the in-memory engine it
errors or happens to work. Nothing in the library can see the flags it was called with, so `Kind`
is the one place that sets them.

- *Every kernel gives through the library what it gives directly,* the type planned and the rows,
  in both engines.
  #example("utils/plugin/kernels.rs", "every_kernel_plans_and_gives_through_the_library_what_it_does_directly")
- *`agg_lists` is an aggregation through the library too,* as it is in process.
  #example("utils/plugin/agg_lists.rs", "agg_lists_through_the_library_gives_what_it_gives_in_process_in_group_by_select_and_over")

#note(kind: "Polars 0.55.2")[
  The output of a plugin call is named after its first input; the name `field` returns is not
  used, so a caller names the output with `alias`. A plugin reduction in `group_by` does not
  stream: with keys that are not known to be sorted, the streaming engine runs the whole
  `group_by` in memory, with the same result.
]

== Errors and panics

When a kernel refuses, `polaroid_plugin` keeps the error's text for the thread, hands back
nothing, and Polars reads the text and fails the query with "the plugin failed with message:"
before it. The kernel's own text arrives unchanged, at plan time from `field` and at run time
from `call`.

#example("utils/plugin/refusals.rs", "a_kernels_refusal_arrives_through_the_library_with_its_own_text_at_plan_and_at_run_time")

A panic must never leave the library: a Rust panic that unwinds out of a C function ends the
whole process. So every call runs under `catch_unwind`, and a panic becomes the message
"`<NAME>` panicked: `<its text>`". The library's own panic hook still prints the panic to the
error output, which helps a developer find it. It prints once for each call that panics, so a
query in the streaming engine may print it once per morsel; the library leaves the hook alone,
since a library does not change its caller's. The tests load a small kernel library of their own,
`docs_polaroid/plugin/panicking.rs`, whose one kernel panics as a kernel with a bug would; none of the
seven kernels was found to panic on any input.

#example("utils/plugin/panics.rs", "a_panic_when_a_kernel_runs_is_an_error_that_names_the_kernel_in_both_engines")

*A message names no row.* The streaming engine calls an elementwise kernel once for each morsel,
so a row's place inside one call is not its place in the frame, and a kernel cannot know the
latter. A message says what is wrong with the row instead, such as its length, so a user can
find it with a filter.

== The one place for `unsafe`

The standards allow no `unsafe`. A library boundary cannot be written without it: Polars hands
raw pointers in and expects results written through raw pointers. So `unsafe` is allowed in two
places, as small as they can be: `polaroid_plugin/src/abi.rs`, and the module of forwarders
of a kernel library, such as `polaroid_utils/src/exports.rs`. The workspace's table of lints
denies `unsafe_code` in every crate, and each of these files states its exception in its first
attribute, with the reason; so do the example libraries of the tests. Its rules:

- *Every `unsafe fn` says in its one line what its caller must hold,* and the `unsafe` blocks
  inside it use only what that line promises. Clippy's `# Safety` section is turned off in
  `abi.rs` in favour of that line, since a heading and its text take more than one.
- *What can be safe is safe:* reading the kwargs (`kwargs.rs`), running the kernel under
  `catch_unwind` and turning an error or a panic into a message (`caught.rs`), holding the result
  to its field (`promised.rs`), and keeping that message for Polars are plain Rust. The only
  writes through `out` are the one in `call` and the one in `field`.
- *The inputs are read before anything else,* so they are always released, whatever the kwargs or
  the kernel do.
- *Reading the inputs, reading the kwargs, the kernel, and making the result run inside
  `catch_unwind`.* What runs outside it, such as formatting the message, cannot unwind into Polars:
  Rust aborts there instead.
- *A result is written into Polars' empty slot,* never assigned over it, and an error leaves the
  slot empty, which is how Polars knows to read the message.

#snip("../polaroid_plugin/src/abi.rs", item("call"))

#note(kind: "How the tests find the library")[
  A test reads its own path at run time and finds the library beside it: cargo puts the test in
  the `deps` directory of its profile, and the loadable library of `polaroid_utils` in the same
  directory, as `libpolaroid_utils.so` on Linux. `cargo test --workspace` builds the library before
  any test runs, since the tests depend on the crate, and it builds the example libraries
  `panicking`, `another_polars`, `no_rows`, `aborting` and `lying` into the profile's `examples`
  directory. A run of one test binary with `--test` builds no example, so the tests may then load
  an older example: after a change to `polaroid_plugin` or an example, run `cargo build
  --workspace --examples` first, which builds Polars no second time.
]

== Writing a kernel library <kernel-library>

A kernel library outside this workspace is a crate of its own. Its `Cargo.toml` makes it a
loadable library, as that of `polaroid_utils` does, and an `rlib` too only if Rust uses its
kernels:

#snip("../polaroid_utils/Cargo.toml", part("[lib]", end: "crate-type"))

It depends on `polaroid_plugin` from crates.io, in the version of the release it is for, so that
it is built against the crate that the released program was built with:

```toml
polaroid_plugin = "0.3.0"
polars = { version = "=0.55.2", default-features = false }
```

It depends also on `polars` 0.55.2, pinned with `=`, with the features its kernels need, on
`serde` with `derive`, and on `schemars`, whose `JsonSchema` every kernel derives beside
`Deserialize`. It
implements `Library` once and exports `describe` with two forwarders, as `utils` does. `cargo
build --release` writes the library into `target/release`, as `lib<crate>.so` on Linux,
`lib<crate>.dylib` on macOS and `<crate>.dll` on Windows. The debug library of `polaroid_utils` is
about 84 MB, almost all of it Polars' code, since the dev profile builds dependencies without
debug information; the release library, built with fat LTO and `strip`, is about 31 MB.

- *A library is built with the Polars that loads it,* pinned with `=`: for py-polars, the Rust
  Polars that the py-polars release was built from. The ABI's version says nothing about how Arrow
  lays out the columns, and Polars checks only that the major is 0, and for a field that the minor
  is 0 or 1, so a library built with another Polars passes the check and may misread the columns:
  wrong rows or a crash, with no error. The Polars of `polaroid_plugin` must be the library's own
  too, or the types of `Kernel` do not match, which is a compile error.
- *A caller sets the flags from `Kind`* (@plugin-flags). In py-polars, `register_plugin_function`
  takes `plugin_path`, `function_name=NAME`, `args` and `kwargs`, with `is_elementwise=True` for
  `Kind::Elementwise` and `returns_scalar=True` alone for `Kind::ReturnsScalar`. In Rust,
  `FunctionOptions::elementwise()` and `FunctionOptions::aggregation()`.
- *A library must be built to unwind,* which is Cargo's default. With `panic = "abort"` in its
  profile, `catch_unwind` catches nothing, and a kernel's panic ends the process that loaded it:
  Python, or polaroid. So polaroid refuses such a library when it is loaded (@library), since its
  description says it does not unwind; py-polars does not look.
- *A library cannot also use pyo3-polars' derive:* both define `_polars_plugin_get_version`, and
  the link fails.

*From the build to a call,* the library is put into a plugin directory named after the plugin it
describes, `plugins/utils/` beside the pipeline file that calls it; one named otherwise is
refused when it is loaded (@library). In `plugins/utils/` of the user directory, or of the
program's directory, it loads by itself (@trust). Beside the file, with the commands of
@cli-plugins:

+ `polaroid plugins plant.json` lists it as `"not allowed"`, with the reason;
+ `polaroid allow plant.json utils` remembers the library by its real path and the hash of its
  bytes, or `--allow utils` allows it for one command;
+ `polaroid plugins plant.json` then lists it as `"loaded"`;
+ a node calls a kernel as `{"$kernel": "utils.zip_binary", …}` (@library), `polaroid check
  plant.json` gives its columns, and `polaroid run plant.json` writes what it computes.

A library built again has other bytes, and asks again until it is allowed again.

#example("cli/plugins/written.rs", "a_library_put_beside_a_pipeline_file_is_listed_allowed_and_called_by_a_run")
#example("cli/plugins.rs", "a_replaced_library_is_not_allowed_until_it_is_allowed_again")

A caller from Python registers `agg_lists` with `returns_scalar=True` alone, and every other
kernel of `polaroid_utils` with `is_elementwise=True`. What else a caller must give is listed at
the end of @utils.
