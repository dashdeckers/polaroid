// The chapter of the command line: the binary, its arguments, `check`, `run`, `hand-over`, the log.
#import "figures.typ": *

= The command line <cli>

The crate `polaroid` is a binary, and only a binary: it has no `lib.rs`. It is for a person at a
terminal, and for a script or an LLM tool that wants the result of a check as data. It checks and
runs pipeline files and hands an output directory over; plugins come next. Each rule
below is held by a test in `docs/cli`, which runs the real binary as a child process, started in
a directory of its own in the temporary directory.

#snip("../polaroid/src/main.rs", item("main"))

*`main` makes the registry of the built-in blocks once, and passes it to every command that needs
it,* so a program of its own could one day hand in its own blocks without the command line
changing shape (@overview). Making it takes a few milliseconds, so `--help` pays for it too.

== The arguments

The arguments are read by hand, with one `match` over the command, and no crate. Each command
takes its words and the flags it knows from the arguments after it, in any order, and then says
how many words it takes. A path stays as the system gave it.

#snip("../polaroid/src/args.rs", part("pub const USAGE", end: "\";"))

- *`--help` anywhere among the arguments prints the usage on the standard output and ends with
  0,* so `check --help` asks for help and is no mistake. `--version` prints the version of Polars
  that pipeline files are for, `polaroid for Polars 0.55.2`, read from Polars itself. polaroid has
  no releases of its own: the Polars version is what ties a file and a plugin to a build. It is
  read only as the first argument, and what follows it is not looked at.
  #example("cli/usage.rs", "help_prints_the_usage_on_the_standard_output_and_ends_with_0")
  #example("cli/usage.rs", "version_names_the_polars_that_pipeline_files_are_for")
- *A mistake in the arguments says what is wrong on the error output, then prints the usage, and
  ends with 2:* "no command is given", "`frob` is not a command", "`--verbos` is not a flag of
  `run`", "`run` takes a pipeline file", "`hand-over` takes one pipeline file, and `b.json` is one
  more". An argument that begins with `-` is a flag, so a file named `-x` is given as `./-x`, and
  a lone `-` is no file.
  #example("cli/usage.rs", "a_mistake_in_the_arguments_says_what_is_wrong_prints_the_usage_and_ends_with_2")
  #example("cli/usage.rs", "a_file_whose_name_begins_with_a_dash_is_given_with_its_directory")

== Standard output and error output

*The standard output has JSON only, for a script; the error output has lines for a person.* A
fault of `check` is in both. A script reads the JSON and the status and never the lines: a
reason of Polars runs over several lines there. The status tells the cases apart:

#{
  set par(justify: false)
  table(
    columns: (auto, auto, 1fr),
    stroke: none,
    inset: (x: 6pt, y: 4pt),
    table.header[*Status*][*Means*][*When*],
    [0], [done], [`--help`, `--version`; `check` found no fault; `run` wrote every target;
      `hand-over` handed the directory over],
    [1], [the file has faults], [it does not read, it is for another Polars, or a node is
      faulty; for `hand-over`, the file names no output directory that can be used],
    [2], [polaroid was used wrongly], [a mistake in the arguments],
    [3], [the command failed], [`run`: nothing to run, the output directory or its log refused,
      the run failed; `hand-over`: the directory cannot be taken; `check`, `--help`,
      `--version`: the standard output cannot be written],
  )
}

- *Printing never panics,* not even into a pipe whose reader has ended, as `head` does after its
  lines: every line is written to the locked output. A closed pipe is no failure, since its
  reader has gone, and the command still ends with its own status.
  #example("cli/check/disk.rs", "printing_into_a_closed_pipe_is_no_panic")
- *A standard output that cannot be written for another reason ends with 3,* such as a full disk,
  with "the standard output cannot be written: …" on the error output, so a script does not take
  a cut JSON for a result.
  #example("cli/check/disk.rs", "a_standard_output_that_cannot_be_written_ends_with_3")
- *A pipeline file cannot make the binary panic or hang:* `Document::load` refuses what is not a
  file, such as a FIFO or `/dev/zero`, and reads the JSON only up to its first mistake (@core),
  and `check` is total, so whatever the file has is a fault. A source that is a FIFO still makes
  the check wait for its writer.
  If polaroid's own code panicked anyway, Rust would print "thread 'main' panicked at …" on the
  error output, the standard output would have nothing, and the status would be 101, which a
  script reads as a failure of polaroid itself. There is no hook of its own for it. A panic of
  Polars or of a plugin inside a check is caught by the core as a fault at stage `Panic`, but
  Rust's hook has already printed its text on the error output, before the fault's line.

== Opening a file

A command that takes a pipeline file opens it in two steps: `Document::load`, then `check` with
the registry that `main` made and the file's own directory, `parent()` of the path as given. No
plugin is loaded yet, so the table of kernels is empty and a `$kernel` call is a fault of its
node, "no kernel is called 'utils.any'"; the user directory is not read.

#snip("../polaroid/src/opened.rs", item("opened"))
#example("cli/check.rs", "a_kernel_call_is_a_fault_of_its_node_since_no_plugin_is_loaded")

- *A relative source is read from the pipeline file's directory, wherever the binary is started.*
  The path is handed to `check` as given, and nothing is made absolute; a file named without a
  directory, `plant.json`, has the empty directory, which is where it lies. The command line never
  sets the working directory. The path as given counts: a file reached through a link reads from
  the link's directory, as the shell sees it, not from the directory of the file it points to.
  #example("cli/check/disk.rs", "a_relative_source_is_read_from_the_pipeline_files_directory_wherever_polaroid_starts")

== `check`

`check <file>` prints one JSON object on one line of the standard output, also when the file has
faults, and each fault on the error output as a line, as `Fault` writes itself: `odd, at /n, row
3: why`. It ends with 1 if there is a fault, else with 0. Here is what a test compares it with,
spread out, for a table `trips` and a filter `draft` that reads nothing yet:

#snip("cli/check.rs", item("DRAFT"))

- *`faults` are the pipeline's faults in order,* the file's own first, each with its node, stage,
  pointer, row and reason as the core keeps them; one of each stage that a check finds is shown.
  A reason of Polars may run over several lines, and then so does its line on the error output.
  #example("cli/check.rs", "check_prints_each_fault_as_json_and_as_a_line_and_ends_with_1")
- *`columns` has every frame of every node in order that has columns,* each column as its name
  and its type as Polars writes it, `f64`, `str`, `list[i64]`, the same text as the run's "the run
  gave the columns …". A node with no frame here is in `faults` or `incomplete`, or is a use.
  #example("cli/check.rs", "check_prints_the_columns_of_every_frame_as_json_and_ends_with_0")
- *A use of a group has no frame of its own: the nodes inside it are listed under its path.* The
  output `left/written` that a reader wires is the frame `left/written/frame` of the use's
  `output` node `written`.
  #example("cli/check/groups.rs", "the_frames_inside_a_use_are_listed_under_its_path_and_its_output_is_its_output_nodes_frame")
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

- *A faulty group that no node uses prints nothing and ends with 0:* its fault is only in
  `Pipeline::holes`, and `check` prints no holes of a group.
  #example("cli/check/groups.rs", "a_faulty_group_that_no_node_uses_prints_nothing_and_ends_with_0")

== `run`

`run <file>` runs every node that writes, from the sources to the targets, into the file's output
directory in swap mode (@run), and prints nothing on the standard output. Its steps, the first
that fails ending it:

+ The file is opened as for `check`. *Any fault refuses the run:* each fault's line, nothing
  written, status 1. A run never writes the part of a file that happens to be sound.
+ Each incomplete node that would write is said, "`draft` is incomplete and writes nothing:
  input 'frame' is not wired", and the run goes on without it.
+ A file with no node that writes ends with 3: "the file has no node that writes: there is nothing
  to run". A run is asked to write, so having nothing to write is the command failing, not a
  fault of the file.
+ The output directory is the one the file names, in its directory (`Output::named`), opened by
  `Output::open`, then its log. A refusal of either ends with 3 and its fault's line: a directory
  with files that is not polaroid's, or another run of the command line that holds the log,
  "another run is writing into `/data/plant/out`".
+ `polaroid_run::run` with every writer and no frame.
+ Done: "wrote `rows.csv`, `sub/rows.parquet` into `/data/plant/out` in 0.41 s", the targets as
  the file writes them, the output directory's real path, and the seconds since the command
  started. Status 0.
+ Failed: the fault's line, status 3. A fault of Polars names no node, since Polars does not say
  which plan failed; then a second line says "Polars does not say which node failed: run again
  with `--locate` to find it, which runs each node above the targets alone". With `--locate` the
  runner's `locate` runs instead, and says "the first node that fails alone: …" with that node's
  fault, or "no node fails alone".

#snip("../polaroid/src/run.rs", item("ran", body: false))

- *A run writes every target into the output directory, from sources read in the file's
  directory, wherever it is started.*
  #example("cli/run.rs", "run_writes_every_target_into_the_output_directory_and_prints_nothing_on_the_standard_output")
- *A second run replaces its own targets and touches nothing else,* and leaves nothing in
  `.polaroid_run` but the lock and the log.
  #example("cli/run.rs", "a_second_run_replaces_its_own_targets_and_touches_nothing_else")
- *Each incomplete writer is said, and the run goes on.*
  #example("cli/run.rs", "an_incomplete_writer_is_said_and_the_run_goes_on")
- *A file with a fault writes nothing, not even the output directory.*
  #example("cli/run.rs", "run_refuses_a_file_with_a_fault_and_writes_nothing")
- *A file without a writer has nothing to run.*
  #example("cli/run.rs", "a_file_without_a_writer_has_nothing_to_run_and_ends_with_3")
- *A failure of Polars ends with 3 and leaves the old targets,* and the line after it tells of
  `--locate`; Polars' own text may run over several lines.
  #example("cli/run/failed.rs", "a_failure_of_polars_ends_with_3_names_no_node_and_tells_of_locate")
  #example("cli/run/failed.rs", "with_locate_a_failed_run_names_the_first_node_that_fails_alone")
- *A fault that names its node, or is no failure of Polars, says nothing of `--locate`,* even
  when it is given: a run refused because a node reads a file that the run writes, by its real
  path.
  #example("cli/run/failed.rs", "a_failed_run_whose_fault_names_a_node_tells_nothing_of_locate")
- *A second run into the same directory is refused while the first holds its log,* and writes
  nothing.
  #example("cli/run/failed.rs", "a_second_run_is_refused_while_the_first_holds_its_log")
- *`check` writes nothing into an output directory a run made,* its log included.
  #example("cli/run.rs", "check_writes_nothing_into_an_output_directory_that_a_run_made")

The line after a failure is chosen by the fault's shape alone, no node and stage `Run` or
`Panic`, never by its text. So a refusal of the runner's own that names no node, such as old
targets left in `.polaroid_run/old`, is followed by the line about `--locate` too.

== `hand-over`

`hand-over <file>` hands the output directory of a file over to polaroid, whatever it has in it,
by `Output::hand_over` (@run). It loads no plugin and writes no log: it needs only the output
directory, which `check` finds with the built-in blocks alone. A file that names no output
directory that can be used ends with 1, with the file's fault; a directory that cannot be taken
ends with 3, with its refusal. Done, also for a directory that is polaroid's already: "`/data/plant/out`
is polaroid's now: a run replaces its own targets there and touches nothing else".

- *`run` refuses a directory with files until a person hands it over,* and then replaces only its
  own targets there.
  #example("cli/hand_over.rs", "run_refuses_a_directory_with_files_until_hand_over_takes_it")
  #example("cli/hand_over.rs", "a_refused_file_ends_hand_over_with_1_and_a_directory_it_cannot_take_with_3")

== The log

Each run of the command line writes `.polaroid_run/log` in its output directory, opened by
`Output::log` (@run): locked, so a second run is refused before it can empty it, and made anew by
each run. Every error of opening it stops the command, with status 3. A line that cannot be
written afterwards is said once, "the log `…` cannot be written: …; the run goes on without it",
and the run goes on without the log.

Each line starts with the seconds since the command started, with three decimals. The lines
before the log opens are kept and written when it opens, so a run refused before that leaves no
log. A run logs:

- the command line as given, and `polaroid for Polars 0.55.2`;
- how many nodes were checked, how many of them are incomplete, and how long the check took; a
  file with a fault never reaches the log, so it has no count of faults;
- each incomplete writer, the pipeline file's real path, the output directory's, and the writers;
- with `--verbose`, the plan of each writer's frame as Polars optimizes it, from `explain`, or
  the text of the fault or panic that stopped it;
- how long the run took, then what it printed: the line of the targets written, or the fault, the
  line about `--locate`, and the answer of `locate`.

#snip("../polaroid/src/log.rs", item("Log"), item("To"))

- *The log is made anew by each run, and has the plans only when `--verbose` asks.*
  #example("cli/run/log.rs", "the_log_is_made_anew_by_each_run_and_has_the_plans_only_when_verbose")

== What it does not do

- *`-`, a pipeline file from the standard input:* such a file has no directory, so no output
  directory, no plugins beside it and no start for relative sources.
- *`catalog`, the list of blocks and their schemas:* nobody in scope reads it; the editor and an
  LLM tool would, from the registry and `Kernels::list`.
- *A thread of its own:* every command runs on the main thread. `check` finds the columns one
  step at a time, so its stack does not grow with the length of a chain (@core), and a run of a
  chain of five thousand nodes is pinned on a test thread's smaller stack (@run).
- *`--direct`,* a run in direct mode: no caller of the command line needs a run that leaves cut
  targets, and swap needs only the room of the old targets and the new.
- *A signal handler:* a run stopped by Ctrl-C leaves what the runner says of a run killed (@run).
