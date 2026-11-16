// The chapter of the command line: the binary, its arguments, its outputs, and `check`.
#import "figures.typ": *

= The command line <cli>

The crate `polaroid` is a binary, and only a binary: it has no `lib.rs`. It is for a person at a
terminal, and for a script or an LLM tool that wants the result of a check as data. Today it
checks a pipeline file; `run`, `hand-over`, the log and plugins come next. Each rule
below is held by a test in `docs/cli`, which runs the real binary as a child process, started in
a directory of its own in the temporary directory.

#snip("../polaroid/src/main.rs", item("main"))

*`main` makes the registry of the built-in blocks once, and passes it to every command that needs
it,* so a program of its own could one day hand in its own blocks without the command line
changing shape (@overview). Making it takes a few milliseconds, so `--help` pays for it too.

== The arguments

The arguments are read by hand, with one `match` over them, and no crate. A path stays as the
system gave it, so a pipeline file whose name is not UTF-8 is read on Unix.

#snip("../polaroid/src/args.rs", part("pub const USAGE", end: "\";"))

- *`--help` prints the usage on the standard output and ends with 0;* `--version` prints the
  version of Polars that pipeline files are for, `polaroid for Polars 0.55.2`, read from Polars
  itself. polaroid has no releases of its own: the Polars version is what ties a file and a plugin
  to a build. Each is read only as the first argument, and what follows it is not looked at.
  #example("cli/usage.rs", "help_prints_the_usage_on_the_standard_output_and_ends_with_0")
  #example("cli/usage.rs", "version_names_the_polars_that_pipeline_files_are_for")
- *A mistake in the arguments says what is wrong on the error output, then prints the usage, and
  ends with 2:* "no command is given", "`frob` is not a command", "`--verbos` is not a flag of
  `check`", "`check` takes a pipeline file", "`check` takes one pipeline file, and `b.json` is one
  more". An argument that begins with `-` is a flag, so a file named `-x` is given as `./-x`, and
  a lone `-` is no file.
  #example("cli/usage.rs", "a_mistake_in_the_arguments_says_what_is_wrong_prints_the_usage_and_ends_with_2")

== Standard output and error output

*The standard output has JSON only, for a script; the error output has lines for a person.*
Nothing is printed on both. The status tells the cases apart:

#{
  set par(justify: false)
  table(
    columns: (auto, auto, 1fr),
    stroke: none,
    inset: (x: 6pt, y: 4pt),
    table.header[*Status*][*Means*][*When*],
    [0], [done], [`--help`, `--version`; `check` found no fault],
    [1], [the file has faults], [it does not read, it is for another Polars, or a node is
      faulty],
    [2], [polaroid was used wrongly], [a mistake in the arguments],
    [3], [the command failed], [comes with `run`: the output directory refused, Polars failed],
  )
}

- *Printing never panics,* not even into a pipe whose reader has ended, as `head` does after its
  lines: every line is written to the locked output, and an error there is ignored. The command
  still ends with its own status.
  #example("cli/check/disk.rs", "printing_into_a_closed_pipe_is_no_panic")
- *A file cannot make the binary panic,* since `check` is total: whatever the file has is a fault.
  If polaroid's own code panicked anyway, Rust would print "thread 'main' panicked at …" on the
  error output, the standard output would have nothing, and the status would be 101, which a
  script reads as a failure of polaroid itself. There is no hook of its own for it. A panic of
  Polars or of a plugin inside a check is caught by the core as a fault at stage `Panic`, but
  Rust's hook has already printed its text on the error output, before the fault's line.

== Opening a file

A command that takes a pipeline file opens it in three steps: `Document::load`, the built-in
blocks of the registry, and `check` with the file's own directory, `parent()` of the path as
given. No plugin is loaded yet, so the table of kernels is empty and a `$kernel` call is a fault
of its node, "no kernel is called 'utils.x'"; the user directory is not read.

#snip("../polaroid/src/opened.rs", item("opened"))

- *A relative source is read from the pipeline file's directory, wherever the binary is started.*
  The path is handed to `check` as given, and nothing is made absolute; a file named without a
  directory, `plant.json`, has the empty directory, which is where it lies. The command line never
  sets the working directory.
  #example("cli/check/disk.rs", "a_relative_source_is_read_from_the_pipeline_files_directory_wherever_polaroid_starts")

== `check`

`check <file>` prints one JSON object on one line of the standard output, also when the file has
faults, and each fault on the error output as a line, as `Fault` writes itself: `odd, at /n, row
3: why`. It ends with 1 if there is a fault, else with 0. Shown here over several lines:

```json
{"faults": [{"node": "few", "at": "/options/subset", "row": null, "stage": "Plan",
             "why": "no column is found by cs.matches(\"^zzz$\")"}],
 "incomplete": [{"node": "draft", "at": null, "row": null, "stage": "Graph",
                 "why": "input 'frame' is not wired"}],
 "columns": {"trips/frame": [["day", "str"], ["km", "f64"], ["stops", "list[i64]"]]}}
```

- *`faults` are the pipeline's faults in order,* the file's own first, each with its node, stage,
  pointer, row and reason as the core keeps them; one of each stage that a check finds is shown.
  A reason of Polars may run over several lines, and then so does its line on the error output.
  #example("cli/check.rs", "check_prints_each_fault_as_json_and_as_a_line_and_ends_with_1")
- *`columns` has every frame of every node in order that has columns,* each column as its name
  and its type as Polars writes it, `f64`, `str`, `list[i64]`, the same text as the run's fault of
  columns. A use of a group has none of its own: its inner nodes are listed under their paths.
  #example("cli/check.rs", "check_prints_the_columns_of_every_frame_as_json_and_ends_with_0")
- *`incomplete` has the fault of each node that is not wired yet,* which is no fault of the file,
  so it does not change the status.
  #example("cli/check.rs", "an_incomplete_node_is_listed_and_is_no_fault")
- *A file that does not read, or is refused as a whole, is one fault of stage `File` with no
  node,* in the same JSON with no columns: a missing file, a file that is not JSON, JSON that is
  no document, a file for another Polars.
  #example("cli/check.rs", "a_file_that_does_not_read_or_is_refused_whole_is_one_fault_of_stage_file_and_ends_with_1")
- *The same file prints the same bytes every time,* on both outputs.
  #example("cli/check.rs", "the_same_file_prints_the_same_bytes_every_time")
- *`check` writes nothing,* not the output directory, not a log, and nothing in the user
  directory.
  #example("cli/check/disk.rs", "check_writes_nothing_and_makes_no_output_directory")

`check` prints no holes of a group, and nothing of a faulty group that no node uses: its fault
is only in `Pipeline::holes`, so such a file ends with 0.

== What it does not do

- *`-`, a pipeline file from the standard input:* such a file has no directory, so no output
  directory, no plugins beside it and no start for relative sources.
- *`catalog`, the list of blocks and their schemas:* nobody in scope reads it; the editor and an
  LLM tool would, from the registry and `Kernels::list`.
- *A thread of its own:* every command runs on the main thread. `check` finds the columns one
  step at a time, so its stack does not grow with the length of a chain (@core).
