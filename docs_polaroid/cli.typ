// The chapter of the command line: the binary, its arguments, its commands, plugins, the log.
#import "figures.typ": *

= The command line <cli>

The crate `polaroid` is a binary, and only a binary: it has no `lib.rs`. It is for a person at a
terminal or with a double click, and for a script or an LLM tool that wants the result of a check
as data. It opens the editor's window, checks and runs pipeline files, hands an output directory
over, and lists and allows plugins. Each rule
below is pinned by a test in `docs_polaroid/cli`, which runs the real binary as a child process, started in
a directory of its own in the temporary directory.

#snip("../polaroid/src/main.rs", item("main"))

*`main` makes the registry of the built-in blocks and the block `plot` once, and passes it to
every command that needs it,* so a program of its own could one day hand in its own blocks
without the command line changing shape (@overview). `check`, `run` and `plugins` add the plugins of
their one
file to it, with their groups (@cli-plugins), since a process opens one file. Making it takes a few
milliseconds, so `--help` pays for it too. *`main` alone reads the environment,* once: the
arguments, the variable `POLAROID_USER_DIRECTORY`, the home directory by `std::env::home_dir`, and
the program's own directory. It hands them to `User::new` (@trust) and passes the user directory
down like the registry, and the tests set each value on the child they start. Below `main`, only
`gui` reaches for the process, on Windows, to find the program and start it again. The crates it
calls read the rest: `as_child` reads `POLAROID_CHILD` (@work), the window finds the program to
start its workers, and iced reads `ICED_BACKEND` and `WGPU_BACKEND` (@gui). The runner reads the
home to refuse it as an output directory (@run), and `find` makes a relative plugins directory
absolute from the working directory (@library). *A command that needs a user
directory and has none is refused in `main`,* in one place, so `check`, `run`, `plugins` and `allow`
take a `User` that exists.

== The arguments

The arguments are read by hand, with one `match` over the command, and no crate. Each command
takes its words and the flags it knows from the arguments after it, in any order, and then says
how many words it takes. A path stays as the system gave it.

#snip("../polaroid/src/args.rs", part("pub const USAGE", end: "\";"))

- *`--help` anywhere among the arguments prints the usage on the standard output and ends with
  0,* so `check --help` asks for help and is no mistake. `--version` prints the release and the version
  of Polars that pipeline files are for, `polaroid 0.3.0 for Polars 0.55.2`: the release is the
  version of the crate `polaroid`, which the tag of a release is named after, and the other is read
  from Polars itself. The Polars version is what ties a file and a plugin to a build. It is read
  only as the first argument, and what follows it is not looked at, except `--help`.
  #example("cli/usage.rs", "help_prints_the_usage_on_the_standard_output_and_ends_with_0")
  #example("cli/usage.rs", "version_names_the_release_and_the_polars_that_pipeline_files_are_for")
- *A mistake in the arguments says what is wrong on the error output, then prints the usage, and
  ends with 2:* "`frob` is not a command", "`--verbos` is not a flag of `run`", "`run` takes a
  pipeline file", "`hand-over` takes one pipeline file, and `b.json` is one more", "`--allow`
  takes the name of a plugin". An argument that begins with `-` is a flag, so a
  file named `-x` is given as `./-x`, and a lone `-` is no file.
- *`--allow <plugin>` is two words,* and may be given several times. `--allow=utils` is not read:
  one spelling is enough, and it is the one the usage shows, so it is a flag `check` does not
  know.
  #example("cli/usage.rs", "a_mistake_in_the_arguments_says_what_is_wrong_prints_the_usage_and_ends_with_2")
  #example("cli/usage.rs", "a_file_whose_name_begins_with_a_dash_is_given_with_its_directory")

== Standard output and error output

*The standard output has JSON only, for a script; the error output, standard error, has lines for a
person.* A fault of `check` is in both. A script reads the JSON and the status and never the lines:
a reason of Polars runs over several lines there. The status tells the cases apart:

#{
  set par(justify: false)
  table(
    columns: (auto, auto, 1fr),
    stroke: none,
    inset: (x: 6pt, y: 4pt),
    table.header[*Status*][*Means*][*When*],
    [0], [done], [`--help`, `--version`; `check` found no fault; `run` wrote every target;
      `hand-over` handed the directory over; the window of `gui` was closed; on Windows,
      `polaroid` alone started its window in a second process],
    [1], [the file has faults], [it does not read, it is for another Polars, or a node is
      faulty; for `hand-over`, the file names no output directory that can be used],
    [2], [polaroid was used wrongly], [a mistake in the arguments; `--allow` of `check` or
      `run`, or `allow`, names no plugin beside the file],
    [3], [the command failed], [`check`, `run`, `plugins`, `allow`: there is no user directory;
      `--allow` of `check` or `run`, or `allow`, names a plugin beside the file that `find`
      refused; `run`: nothing to run, the output directory or its log refused, the run failed;
      `hand-over`: the directory cannot be taken; `allow`: `allowed.json` does not read or cannot
      be written, or another program allows; `gui`: the window cannot be opened, or on Windows
      cannot be started in a second process; `check`, `plugins`, `--help`, `--version`: the
      standard output cannot be written],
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

`check` and `run` open a pipeline file in three steps: `Document::load`, then the plugins that may
load are loaded and make the table of kernels (@cli-plugins), and every plugin found is added to
the registry that `main` made with its groups, then `check` with that registry, that table, and
the file's own directory, `parent()` of the path as given. *A file
that does not read loads no plugin.* A call of a kernel that no plugin found has is a fault of its
node, "no kernel is called 'utils.any'". `hand-over` loads no plugin: it checks with the registry
`main` made and an empty table.

#snip("../polaroid/src/opened.rs", item("loaded"), item("opened"))
#example("cli/check.rs", "a_call_of_a_kernel_no_plugin_has_is_a_fault_of_its_node")

- *A relative source is read from the pipeline file's directory, wherever the binary is started.*
  The path is handed to `check` as given, and nothing is made absolute; a file named without a
  directory, `plant.json`, has the empty directory, which is where it lies. The command line never
  sets the working directory. The path as given counts: a file reached through a link reads from
  the link's directory, as the shell sees it, not from the directory of the file it points to,
  and so it also has its own output directory there.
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

- *A faulty group that no node uses is no fault and ends with 0:* its fault is only in
  `Pipeline::holes`, and `check` prints no holes of a group.
  #example("cli/check/groups.rs", "a_faulty_group_that_no_node_uses_is_no_fault_and_ends_with_0")

== `run`

`run <file>` runs every node that writes, from the sources to the targets, into the file's output
directory in swap mode (@run), and prints nothing on the standard output. Its steps, the first
that fails ending it:

+ The file is opened as for `check`. *Any fault refuses the run:* each fault's line, nothing
  written, status 1. A run never writes the part of a file that happens to be sound.
+ Each incomplete node that would write is said, "`draft` is incomplete and writes nothing:
  input 'frame' is not wired", and the run goes on without it; an incomplete node that writes
  nothing is not said.
+ A file with no enabled node that writes ends with 3: "the file has no enabled node that writes:
  there is nothing to run", one text for a file with no writer and one whose writers are all
  not enabled. A run is asked to write, so having nothing to write is the command failing, not a
  fault of the file.
+ The output directory is the one the file names, in its directory (`Output::named`), opened by
  `Output::open`, then its log. A refusal of either ends with 3 and its fault's line: a directory
  with files that is not polaroid's, or another run of the command line that holds the log,
  "another run is writing into `/data/plant/out`".
+ `polaroid_run::run_with` with every writer, no frame and no kept rows. The runner finds the
  kept frames above the writers itself (@run), and each level it collects is a line of the log.
+ Done: "wrote `rows.csv`, `sub/rows.parquet` into `/data/plant/out` in 0.41 s", the targets as
  the file writes them, the output directory's real path, and the seconds since the command
  started. Status 0.
+ Failed: the fault's line, status 3. A fault of Polars is of stage `Run` and names no node, since
  Polars does not say which plan failed; then a second line says "Polars does not say which node
  failed: run again with `--locate` to find it, which runs each node above the targets alone".
  With `--locate` the runner's `locate` runs instead, and says "the first node that fails alone:
  …" with that node's fault, or "no node fails alone". *`--locate` costs far more than a run:*
  each node above the targets is run alone with all above it up to a kept frame, so a long chain
  costs far more than a run. The log has the time the search took.

#snip("../polaroid/src/run.rs", item("ran", body: false), item("failed", body: false))

- *A run writes every target into the output directory, from sources read in the file's
  directory, wherever it is started.*
  #example("cli/run.rs", "run_writes_every_target_into_the_output_directory_and_prints_nothing_on_the_standard_output")
- *A second run replaces its own targets and touches nothing else,* and leaves nothing in
  `.polaroid_run` but the lock and the log.
  #example("cli/run.rs", "a_second_run_replaces_its_own_targets_and_touches_nothing_else")
- *Each incomplete writer is said, and the run goes on;* an incomplete `filter` is not said.
  #example("cli/run.rs", "an_incomplete_writer_is_said_and_the_run_goes_on")
- *A file with a fault writes nothing, not even the output directory.*
  #example("cli/run.rs", "run_refuses_a_file_with_a_fault_and_writes_nothing")
- *A level of kept frames that fails names the kept frames it was collecting,* ends with 3 and the
  line about `--locate`, and writes no target: "collecting the kept frames 'rows/frame': …".
  #example("cli/run/failed.rs", "a_failed_level_names_the_kept_frames_it_was_collecting_and_writes_nothing")
- *A file without a writer has nothing to run.*
  #example("cli/run.rs", "a_file_without_a_writer_has_nothing_to_run_and_ends_with_3")
- *A failure of Polars ends with 3 and leaves the old targets,* and the line after it tells of
  `--locate`; Polars' own text may run over several lines.
  #example("cli/run/failed.rs", "a_failure_of_polars_ends_with_3_names_no_node_and_tells_of_locate")
- *`--locate` names the first node that fails alone,* here a strict cast, the third node of five.
  #example("cli/run/failed.rs", "with_locate_a_failed_run_names_the_first_node_that_fails_alone")
- *A fault that names its node, or is no failure of Polars, says nothing of `--locate`,* even
  when it is given, and nothing is searched: a run refused because a node reads a file that the
  run writes, by its real path; another run that holds the lock; old targets left in
  `.polaroid_run/old`. The runner's refusals of the output directory are of stage `Output`.
  #example("cli/run/failed.rs", "a_failed_run_whose_fault_names_a_node_tells_nothing_of_locate")
  #example("cli/run/failed.rs", "a_refusal_of_the_output_directory_tells_nothing_of_locate_and_looks_for_no_node")
- *A second run into the same directory is refused while the first holds its log,* writes
  nothing, and leaves the first run's log as it is.
  #example("cli/run/failed.rs", "a_second_run_is_refused_while_the_first_holds_its_log")
- *`check` writes nothing into an output directory a run made,* its log included.
  #example("cli/run.rs", "check_writes_nothing_into_an_output_directory_that_a_run_made")
- *The demo of a release has no fault, and a run writes all it says.* `demo/fan_hall.json` is a
  pipeline whose notes are a tutorial for the editor. It reads no data file, so the file a
  release packs is itself checked and run, with `utils` and its groups in the user directory. It
  writes two tables, a picture of the wave and one of the peaks for each of six fans, and two
  pictures of them all, and the first row of its summary is the loudest fan, as its notes say.
  #example("cli/run/demo.rs", "the_demo_has_no_fault_and_no_incomplete_node")
  #example("cli/run/demo.rs", "a_run_of_the_demo_writes_its_tables_and_pictures_and_its_summary_begins_with_the_loudest_fan")

The line after a failure is chosen by the fault's stage and node alone, never by its text.

== `hand-over`

`hand-over <file>` hands the output directory of a file over to polaroid, whatever it has in it,
by `Output::hand_over` (@run). It loads no plugin, so it needs no user directory, and it writes no
log. It needs only the output directory, which `check` finds with the registry of `main` alone,
so faults of nodes do not matter to it. A file that names no output directory that can be used
ends with 1, with the file's fault; a directory that cannot be taken ends with 3, with its
refusal. When it is done, also for a directory that is polaroid's already, it says:
"`/data/plant/out` is polaroid's now: a run replaces its own targets there and touches nothing
else".

- *`run` refuses a directory with files until a person hands it over,* and then replaces only its
  own targets there.
  #example("cli/hand_over.rs", "run_refuses_a_directory_with_files_until_hand_over_takes_it")
  #example("cli/hand_over.rs", "a_refused_file_ends_hand_over_with_1_and_a_directory_it_cannot_take_with_3")
- *Faults of nodes do not stop `hand-over`.*
  #example("cli/hand_over.rs", "hand_over_needs_only_the_output_directory_so_faults_of_nodes_do_not_stop_it")

== `gui`

`gui <file>` opens the file in the editor's window (@gui) and ends when the window is closed.
The file is loaded first, so one that does not read ends with 1 and its fault, with no window;
a window that cannot be opened ends with 3, but with no display at all iced panics. `--allow`
allows a plugin beside the file while the window is open. The window opens with no user
directory too: its worker then loads no plugin, the sidebar says why, and a word on a plugin
cannot be written.

With no file, or with one that is not there yet, the window opens on a new file with no nodes.
Nothing is written until Save or the first checkpoint (@gui-history). Save asks where to write a
file that was given no name.
`polaroid` with no arguments does what `gui` alone does, so a double click on the program opens
the window.

#snip("../polaroid/src/gui.rs", item("gui"))

On Windows a double click gives the program a console window, which would stay open behind the
editor for as long as it runs. So with no arguments the program there starts `gui` in a second
process, whose console is never shown, and ends at once.

#snip("../polaroid/src/gui.rs", item("apart", attributes: true))

- *`gui` of a file that does not read says its fault and ends with 1, with no window.*
  #example("cli/gui.rs", "gui_of_a_file_that_does_not_read_says_its_fault_and_ends_with_1_with_no_window")
- *With no file, or one that is not there yet, `gui` goes on to its window and writes nothing.*
  #example("cli/gui.rs", "with_no_file_or_one_that_is_not_there_yet_gui_goes_on_to_its_window_and_writes_nothing")
- *Started as a worker, the program serves its blocks and takes no command.* The window's worker
  is `polaroid` itself, started again with `POLAROID_CHILD` set (@work): it then reads no
  argument, and answers the questions on its standard input until they end.
  #snip("../polaroid/src/main.rs", part("started as the worker", end: "Registry::new(blocks)"))
  #example("cli/gui.rs", "started_as_a_worker_the_program_serves_its_blocks_and_takes_no_command")

== Plugins <cli-plugins>

The rules of trust are `polaroid_trust`'s (@trust), and `polaroid_library` finds, loads and
refuses plugins, and decides by those rules which plugins of a pipeline file load, each right
before its load, in one function that the editor calls too (@library-plugins). The command line
gives it `--allow`, a permission for one command, and prints what it returns. The plugins
directories are searched in the order of @trust; `plugins` without a file has the user's and the
program's.

#snip("../polaroid/src/plugins.rs", item("said"))

- *A plugin in the user's or the program's plugins directory loads by itself.*
  #example("cli/plugins.rs", "a_plugin_in_the_user_directory_loads_by_itself")
- *A plugin beside the pipeline file loads only if it is allowed,* remembered by `allow`, or named
  by `--allow` for this one command. Else it is found and not loaded: `check` and `run` say
  "`/data/plant/plugins/utils`: is beside the pipeline file and not allowed: a person allows it
  with `polaroid allow`, or for one command with `--allow`", and each call of it in the file is a
  fault of its node with that reason, "`utils.zip_binary`: the plugin `utils` is beside the
  pipeline file and not allowed: …". The reason has no command to paste: the JSON of `check` is
  for scripts and LLM tools, and a tool that read a command could run it, so the person's
  decision would be gone; nor does a path need quoting for a shell. `polaroid_library::plugins`
  puts a `Refused` of its own among the loads, and `kernels` gives a load's reason before "is
  found and not loaded".
  #example("cli/plugins.rs", "a_plugin_beside_the_pipeline_is_found_and_not_loaded_until_allowed_and_its_calls_say_so")
- *No command loads a plugin beside the file that is not allowed,* and `plugins` loads what `check`
  would load, and nothing more; `allow` and `hand-over` load none. A test reads what glibc's loader
  says of each command with `LD_DEBUG=files`, and sees `check` load the user's own plugin, so it
  cannot pass because the variable was ignored.
  #example("cli/plugins/loads.rs", "no_command_loads_a_plugin_beside_the_file_that_is_not_allowed_and_check_loads_the_users_own")
- *A plugin beside the pipeline file takes its name before the user's, allowed or not* (@trust):
  the person's `utils` is then refused as "is not used: the name `utils` is taken by …".
  #example("cli/plugins.rs", "the_plugin_beside_the_pipeline_takes_its_name_before_the_users_allowed_or_not")
  So does an entry beside the file that cannot be read, such as a link to nothing: `check` and
  `run` stop at each call of it, "the plugin \`utils\` cannot be read: …", and never compute with
  the person's `utils` instead.
  #example("cli/plugins/taken.rs", "a_link_to_nothing_beside_the_file_takes_its_name_so_check_and_run_stop_at_its_calls")
  A `plugins` beside the file that cannot be read, such as a link to nothing, hides the person's
  plugins of every name: `check` and `run` say its line, and stop at each call of a plugin, "no
  kernel is called 'utils.zip_binary'".
  #example("cli/plugins/taken.rs", "plugins_beside_the_file_that_links_to_nothing_hides_the_users_so_check_and_run_stop")
- *`--allow <plugin>` loads a plugin beside the file for one command and remembers nothing.* A name
  that no plugin beside the file with a library has is a mistake, said as @library-plugins words
  it, status 2, without the usage. A plugin beside the file that `find` refused is told with its
  own line and status 3, by `--allow` and `allow` alike.
  #example("cli/plugins.rs", "the_allow_flag_loads_a_plugin_for_one_command_and_remembers_nothing")
  #example("cli/plugins/allowing.rs", "a_plugin_beside_the_file_that_find_refused_is_told_with_its_reason_by_allow_and_the_flag")
- *The groups of every plugin found are used, and need no permission,* beside the file too, and
  of a plugin whose library is not allowed: a group is JSON of built-in blocks, groups and kernels,
  which can do nothing that the pipeline file itself cannot, and calls only the kernels that load
  (@trust). So a plugin beside the file takes the name of its groups too: a directory
  `plugins/kit/groups/` that came with a file replaces the person's `kit.pick` in that file, and
  the person's `kit` is "not used: the name `kit` is taken by …". A use of `kit.pick` checks and
  runs as any node.
  #example("cli/plugins/groups.rs", "a_group_beside_the_file_is_used_without_a_permission_and_replaces_the_users_of_its_name")
- *A plugin of groups alone has no library, so it loads with no kernels and needs no permission,*
  and a call of a kernel of it names its directory. A directory `plugins/utils/groups/` that came
  with a file so hides the person's installed `utils`, and both lines say where: "`…/user/plugins/utils`:
  is not used: the name \`utils\` is taken by \`/data/plant/plugins/utils\`", then "w, at
  /exprs/0/Alias/0: \`utils.zip_binary\`: the plugin \`utils\` has no library in
  \`/data/plant/plugins/utils\`".
  #example("cli/plugins/groups.rs", "a_plugin_of_groups_alone_beside_the_file_takes_the_users_name_and_a_call_of_it_names_its_directory")
- *A missing plugin, a missing group and a fault inside a group are told at the use,* with the
  node's path, as the core makes them (@core, "Groups of plugins"): "s: no plugin is called
  \`gone\`", "s: the plugin \`kit\` has no group \`nope\`", and "s/kept: Polars cannot tell its
  columns: …" for a node inside the group.
  #example("cli/plugins/groups.rs", "a_missing_plugin_a_missing_group_and_a_fault_inside_a_group_are_told_at_the_use")
- *Each plugin not loaded and each entry refused is a line on the error output* of `check` and
  `run`, before the faults: "`/data/plant/plugins/My-Utils`: `My-Utils` is not a plugin name: …",
  the path, then the reason whose subject it is. `run` also writes them into its log.
  #example("cli/plugins/listed.rs", "refused_plugins_are_printed_with_their_reasons_by_check_and_run_and_not_by_hand_over")
- *An `allowed.json` that does not read allows nothing,* and `check`, `run` and `plugins` say so
  first: "`…/allowed.json` does not read: …; no plugin beside a pipeline is allowed until it is
  fixed or deleted".
  #example("cli/plugins.rs", "a_damaged_allowed_json_allows_nothing_and_allow_does_not_write_over_it")
- *No user directory ends `check`, `run`, `plugins` and `allow` with 3,* `check` too, so that there
  is one rule: "there is no home directory: set POLAROID_USER_DIRECTORY", or "`relative` cannot be
  the user directory: it is not an absolute path". `--help`, `--version`, `hand-over` and `gui` need
  none. The test gives the child a relative variable: without the variable and `HOME`, the
  standard library still finds a home in the password database, so that case cannot be made to
  fail in a test.
  #example("cli/plugins/listed.rs", "without_a_user_directory_a_command_that_loads_plugins_ends_with_3_and_no_other")

=== `plugins`

`plugins [<file>]` prints one JSON list on one line of the standard output: each plugin found, in
name order, with its `name`, its `path` and its `state`, `"loaded"`, `"no library"` for a plugin
of groups alone, `"not allowed"` or `"refused"`, and its `groups` by name when it has any. The
state is the library's: the groups are used whatever it is, beside the file and not allowed too.
Then each entry `find` refused, in the order of the directories,
with the plugin it would be or `null`, a group file that does not read among them. Every entry
that is not loaded has its `reason`. The line about an
`allowed.json` that does not read is on the error output. It ends with 0, or with 1 when the
file does not read, with that fault's line, no JSON and no plugin loaded. Spread out here:

```json
[{"name": "copy", "path": "/data/plant/plugins/copy", "state": "not allowed", "reason": "…"},
 {"name": "utils", "path": "/home/ann/.polaroid/plugins/utils", "state": "loaded"},
 {"name": null, "path": "/data/plant/plugins/My-Utils", "state": "refused", "reason": "…"}]
```

#example("cli/plugins/listed.rs", "plugins_lists_as_json_what_a_check_would_load_and_what_not_and_why")
#example("cli/plugins/groups.rs", "plugins_lists_the_groups_of_each_plugin_a_plugin_of_groups_alone_and_a_refused_group_file")

=== `allow`

`allow <file> <plugin>` remembers the library of the plugin of that name beside the file, by its
real path and the hash of its bytes (@trust), and never loads it. It says on the error output the
real path that `User::allow` returns, and what is true of it: "the library
`/data/build/libpolaroid_utils.so` is allowed for every pipeline file that reaches it, until it
changes", and ends with 0. A plugin in the user's or the program's plugins directory needs
nothing: "`utils` loads by itself from `/home/ann/.polaroid/plugins`", 0. No such plugin, and a
plugin of groups alone beside the file, are the mistakes of `--allow`, 2 (@library-plugins), and
one `find` refused is its line, 3. Each refusal of `polaroid_trust`
is said as it gives it, with 3: an `allowed.json` that does not read, which it never writes over;
another program that allows or forgets, "another program is changing what is allowed in `…`: try
again when it is done"; a user directory it cannot write, "cannot write `…/allowed.lock`: …".

- *`allow` remembers the library by its real path, for every file that reaches it, and later
  commands load it.* The test allows through a link, so the real path is another than the one
  given.
  #example("cli/plugins.rs", "allow_remembers_the_library_by_its_real_path_for_every_file_and_later_commands_load_it")
- *A replaced library is not allowed until it is allowed again,* since its bytes are others.
  #example("cli/plugins.rs", "a_replaced_library_is_not_allowed_until_it_is_allowed_again")
- *`allow` names a plugin beside the file, or ends with 2; the refusals of `polaroid_trust` end
  with 3.*
  #example("cli/plugins/allowing.rs", "allow_naming_no_plugin_beside_the_file_ends_with_2")
  #example("cli/plugins/allowing.rs", "allow_ends_with_3_while_another_program_allows_and_when_the_user_directory_is_not_writable")

== The log

Each run of the command line writes `.polaroid_run/log` in its output directory, opened by
`Output::log` (@run): locked, so a second run is refused before it can empty it, and made anew by
each run. Every error of opening it stops the command, with status 3. A line that cannot be
written afterwards is said once, "the log in `…` cannot be written: …; the run goes on without it",
and the run goes on without the log.

Each entry starts with the seconds since the command started, with three decimals; a plan or a
reason of Polars runs on over the next lines. The lines
before the log opens wait and are written when it opens, so a run refused before that leaves no
log. A run logs:

- the command line as `main` was given it, each argument quoted and escaped as Rust writes it, so
  a space or a newline in a path shows where an argument ends; and `polaroid 0.3.0 for Polars 0.55.2`;
- each plugin not loaded and each entry refused, as printed;
- how many nodes were checked, how many of them are incomplete, and the seconds from the start
  of the command to the end of the check; a file with a fault never reaches the log, so it has no
  count of faults;
- each incomplete writer, the pipeline file's real path as `Output::open` found it, the output
  directory's, and the writers;
- with `--verbose`, the plan of each writer's frame alone as Polars optimizes it, from `explain`,
  or the text of the fault or panic that stopped it; the run hands Polars all writers at once.
  These are the plans without kept frames: above a kept frame they show the whole plan, not the
  rows the run keeps;
- each level of kept frames as it is collected: "collected the kept frames `rows/frame`: 9663.7 MB
  kept, in 41.250 s", in millions of bytes with one decimal. The size is Polars' estimate of the
  rows kept (`DataFrame::estimated_size`), and it counts twice the buffers that two kept frames
  share;
- after a level or the last collect that Polars could not plan with its shared parts (@run, the
  note on Polars 0.55.2), a line that names it: "Polars could not plan the shared parts of the
  collect of the kept frames `high/frame`, `d1/frame`, `d2/frame`, and ran it without sharing
  them: steps read more than once were computed once for each plan that reads them", or "… of the
  last collect and ran it …";
- how long the run took, then what it printed: the line of the targets written, or the fault, the
  line about `--locate`, how long the search took, and the answer of `locate`.

#snip("../polaroid/src/log.rs", item("Log"), item("To"))

- *The log is made anew by each run, and has the plans only when `--verbose` asks.*
  #example("cli/run/log.rs", "the_log_is_made_anew_by_each_run_and_has_the_plans_only_when_verbose")
- *The log has a line for each level of kept frames,* with its frames, the megabytes kept and the
  seconds it took.
  #example("cli/run/log.rs", "the_log_has_a_line_for_each_level_of_kept_frames_with_its_size_and_seconds")
- *The log says when Polars ran the last collect or a level without sharing,* naming which, and
  says nothing of it otherwise.
  #example("cli/run/log.rs", "the_log_says_when_polars_ran_the_last_collect_without_sharing_and_not_otherwise", "the_log_names_the_kept_frames_of_a_level_that_polars_ran_without_sharing")
- *A chain of five thousand nodes is checked and run by the binary,* and the rows its filters keep
  are written (@run).
  #example("cli/chain.rs", "check_and_run_of_a_chain_of_five_thousand_nodes_end_with_the_rows_written")

== What it does not do

- *`-`, a pipeline file from the standard input:* such a file has no directory, so no output
  directory, no plugins beside it and no start for relative sources.
- *`catalog`, the list of blocks and their schemas:* no command prints it. The editor has it
  from its worker, which reads the registry and `Kernels::list` (@work), and an LLM tool could
  read it the same way.
- *A thread of its own:* every command runs on the main thread. `check` finds the columns one
  step at a time, so its stack does not grow with the length of a chain (@core), and a run of a
  chain of five thousand nodes is pinned on a test thread's smaller stack (@run).
- *`--direct`,* a run in direct mode: no caller of the command line needs a run that leaves cut
  targets, and swap needs only the room of the old targets and the new.
- *`forget`,* a permission taken back: `User::forget` does it (@trust), and its only caller is
  the editor (@gui-plugins), so the command line has no command for it.
- *A signal handler:* a run stopped by Ctrl-C leaves what the runner says of a run killed (@run).
