// The chapter of the runner: the output directory, the door, and running a checked pipeline.
#import "figures.typ": *

= Running <run>

The crate `polaroid_run` runs a checked pipeline. It is the only code that writes, replaces or
deletes what a pipeline writes, and it promises three things.

- *A run creates, replaces and deletes files only inside one output directory that polaroid owns,*
  and never touches anything outside it, nor anything inside it but its targets and polaroid's own
  `.polaroid_run`.
- *A failed run in swap mode, the default, leaves the output directory as it was. In direct mode it
  leaves the targets it had begun missing or cut short,* and every other file as it was.
- *This holds against accidents and mistakes:* a link or a file in the way, a hard link at a
  target, a second run, a source that is also a target, a target inside `.polaroid_run`.

It does not hold against these, each said once here:

- *Blocks are trusted code.* A block's `plan` may hold a Polars sink to any path and its `write`
  may call the file system itself; the promise is about polaroid's own code and the built-in
  blocks.
- *Nothing is synced to the disk before a move,* so a loss of power can leave a target empty.
- *A mount point inside a directory target is emptied with it,* since it is no link and so is not
  seen.
- *A run killed during the final moves of a swap leaves targets missing at their places,* with
  the old ones in `.polaroid_run/old`, and every later run is refused until a person puts them back
  or deletes that directory.
- *A mount point on the way to a target makes its move fail,* so the run fails, and in swap mode
  nothing is lost.
- *A bind mount on the same device is not seen as a root* of a file system.
- *A link inside the part of a source from its first glob on* (`data/*/x.csv`, with `data/l`
  a link to the output directory) is not followed when the files read are compared with the targets,
  so in direct mode such a file is cut short before Polars reads it.
- *Another program that changes the output directory at the same moment* is not guarded against.

Each rule below is pinned by a test in `docs_polaroid/run`, named after the rule. The tests make their
directories in the temporary directory and remove them after.

== The output directory

`Output` is the output directory, by its real path. It is opened with the directory and the pipeline
file, and the answer is an `Output` or a fault at stage `Output` that says why in plain words.
*Every fault of the runner about the output directory is of stage `Output`:* a directory
refused, a pipeline that names none, `.polaroid_run` or its `new` that cannot be made, the lock or
the log another run holds, old targets in `.polaroid_run/old`, and an `old` that cannot be deleted
after a finished swap. A directory the file names wrongly is a fault of the file, of stage `File`,
and `named` returns it. So a fault of stage `Run` with no node is always Polars failing: while it
told the columns of a plan before the door opened, or while it ran the plans.

#snip(
  "../polaroid_run/src/output.rs",
  item("Output", body: false),
  item("open", body: false),
  item("hand_over", body: false),
  item("named", body: false),
)

- *The output directory is the one the pipeline file names, joined to the pipeline's directory*
  that `check` was given, so the program that opens it never sets the working directory. A file
  named without a directory names `out` as it is. `named` only joins, and touches nothing on disk.
  When the file or its directory is refused, it returns the file's first fault, which says why:
  "`directory`: `../x` has a `..`, and must be a relative path in the pipeline's directory".
  `check` puts the directory's fault before the other faults of the file, such as an entry of
  `expressions` that is no expression, so this is the fault `named` returns.
  #example("run/output/named.rs", "the_output_directory_is_named_in_the_pipeline_files_directory")
  #example("run/output/named.rs", "a_file_whose_directory_is_refused_names_none_and_says_why")
- *A pipeline that no file made, `Pipeline::default()`, names no directory and has no fault.*
  `named` then says "the file names no output directory that can be used", so that it is total.
  #example("run/output/named.rs", "a_pipeline_no_file_made_names_none_which_is_there_only_so_that_named_is_total")

- *Never an output directory: the home directory itself, the root of a file system, the directory of
  the pipeline file or any directory above it.* So a mistake in the directory's name cannot make
  polaroid own the person's files: "`/home/ann` is the home directory, and cannot be the output
  directory".
  #example("run/output.rs", "the_home_directory_a_root_and_the_pipelines_directory_or_above_are_never_an_output_directory")
- *On Unix a directory on another device than its parent is a root too,* such as a mounted disk or
  `/proc`. On Windows a drive mounted in a directory is not told apart.
  #example("run/output/made.rs", "the_root_of_a_mounted_file_system_is_refused")
- *Directories are compared by their real paths,* the canonical form of what exists, with the names
  that do not exist yet added as given. So `plant/sub/..` is the pipeline's directory, and so is a
  link to it.
  #example("run/output.rs", "directories_are_compared_by_their_real_paths")
- *A directory that has a directory `.polaroid_run` is polaroid's.* `.polaroid_run` has the file
  `lock`, and
  the file `log`, which the command line writes and the editor's Run holds as a lock. It has the
  directory `logs` of the editor's sessions (@gui-log), and, during a swap run, the directories
  `new` and `old`. No target may be inside it. A `.polaroid_run` that is a link or a file is
  refused, by `open` and by a run.
  #example("run/output.rs", "a_directory_with_a_polaroid_run_directory_is_polaroids")
- *A directory that does not exist or is empty is taken:* it is made if need be, and gets
  `.polaroid_run`. Only the directory itself is made: one whose parent does not exist is refused. A
  directory that cannot be listed is refused, and is not taken as empty.
  #example("run/output/made.rs", "a_missing_or_empty_directory_is_taken_and_one_whose_parent_is_missing_is_refused")
  #example("run/output/made.rs", "a_directory_that_cannot_be_listed_is_refused_and_not_taken_as_empty")
- *A directory that has anything else and no `.polaroid_run` is refused until a person hands it over:*
  "`/data/out` has files and no `.polaroid_run`, so it is not polaroid's: a person must hand it over
  first". Handing over is a function of its own, which refuses what opening refuses and then makes
  `.polaroid_run`. No pipeline can call it: a pipeline file names its output directory only inside its
  own directory, and handing a directory over stays an act of a person.
  #example("run/output.rs", "a_directory_with_other_files_is_refused_until_a_person_hands_it_over")
- *A directory inside another output directory is refused,* one with a `.polaroid_run` in any directory
  above it by real path, since a run of the outer pipeline could delete it whole with a directory
  target.
  #example("run/output/made.rs", "an_output_directory_inside_another_is_refused")
- *A file, or a link to nothing, given as the output directory is refused,* and nothing is made.
  #example("run/output/made.rs", "a_link_to_nothing_given_as_the_output_directory_is_refused_and_nothing_is_made")

== One way to every path

Every path the runner makes under the output directory, of a target, of `.polaroid_run`, of its
lock, its log and of
`new` and `old`, is made by one function, `way`, from a list of plain names: none is empty, `.` or `..`,
and none has a `/` or `\`. It looks at each directory on the way before anything is created or moved
there, and notes the directories it makes, so a swap that fails can remove them again.

#snip("../polaroid_run/src/way.rs", item("way", body: false))

- *A link, or a file where a directory must be, is refused,* and a missing directory is made, one at
  a time, only where the run is about to create something. So nothing is ever written through a
  link.
  #example("run/door.rs", "a_file_where_a_directory_must_be_is_refused_and_missing_directories_are_made")
  #example("run/door/links.rs", "a_link_on_the_way_to_a_target_is_refused_and_nothing_is_written_through_it")
- *A target's names are those of the core's `relative`, as written,* split at `/` and at `\`. So
  `pics\a.png` makes the directory `pics` on every platform.
  #example("run/door.rs", "a_backslash_in_a_target_makes_a_directory_on_every_platform")
- *The run takes two rules from the check and checks the rest itself.* `check` has already
  refused a target inside `.polaroid_run`, and two targets where one is the other or inside it;
  the run checks each target's names again, the path to it, the links on it, and the real paths of
  the files read.
  #example("run/door.rs", "a_target_inside_polaroids_own_directory_is_refused_by_the_check_and_never_runs")

== One run at a time

- *A run takes the lock on `.polaroid_run/lock` before it makes anything, and holds it until it ends,*
  with `File::try_lock`. A second run into the same directory is refused at once: "another run is
  writing into `/data/out`", also one that a block's `write` starts. The lock is let go when the
  run ends, also when the program ends.
  #example("run/door/lock.rs", "a_second_run_is_refused_while_another_holds_the_lock")
  #example("run/door/lock.rs", "the_lock_is_held_for_the_whole_run")
- *The lock is a plain file, opened for reading, or created new if nothing is there.* It is the one
  file a run opens when it is already there, and it is never written, so a lock that cannot be
  written still takes a run. It is made before the ways to the
  targets are checked, so it is the one thing a refused run may leave, inside `.polaroid_run`. A link
  at `.polaroid_run` or at `lock` is refused, and nothing is made through it.
  #example("run/door/links.rs", "a_link_at_polaroid_run_or_at_lock_is_refused_and_nothing_is_made_through_it")
  #example("run/door/lock.rs", "a_lock_that_cannot_be_written_still_takes_a_run")

== The log

`Output::log` opens `.polaroid_run/log`. The command line writes there what a run did. The
editor's Run holds it as a lock against another run and writes nothing in it, so it empties the
log of the last run of the command line (@work). It is opened by the same function as the lock,
for writing, so it has the same refusals and the same words. *Every error of `log` stops the
command or the Run:* another run that holds the log, a link or a
directory at it, and a log that cannot be opened or emptied are all one `Fault` of stage `Output`.

#snip("../polaroid_run/src/output.rs", item("log", body: false))

- *The log is made anew by each run, and a second log is refused while one is open.* It is locked
  with `File::try_lock` and emptied only once the lock is taken, so a second run of the command
  line or of the editor into the same directory is refused,
  "another run is writing into `/data/out`", before it can
  empty the first run's log.
  #example("run/door/lock.rs", "the_log_is_made_anew_and_a_second_log_is_refused_while_one_is_open")
- *The log's lock is not the run's,* so a run goes on while another process has its log locked.
  #example("run/door/lock.rs", "a_run_goes_on_while_its_log_is_held")
- *A link or a directory at the log is refused, and nothing is written through a link.* The log
  is written in place, so a hard link at it is emptied with it; making one needs a person who can
  write into `.polaroid_run`.
  #example("run/door/links.rs", "a_link_or_a_directory_at_the_log_is_refused_and_nothing_is_written_through_it")

== Writing aside, then swapping

A target is a file, for `Sink` and `Write`, or a directory, for `WriteFiles`, and *a run replaces
each target whole.* Nothing else in the output directory is touched. The door, `Door` in
`polaroid_run/src/door.rs`, is the only code that creates, moves aside, moves in and deletes
targets; the steps of "Running" open it and finish it.

- *A swap run starts with a new `.polaroid_run/new`.* One left by an earlier run is removed first, in
  both modes: a directory with all in it, a link or a file alone, never followed.
  #example("run/door/leftovers.rs", "a_leftover_new_that_is_a_link_a_file_or_a_full_directory_is_removed_and_not_followed")
- *A run is refused while `.polaroid_run/old` is not empty:* "old targets of an earlier run are in
  `/data/out/.polaroid_run/old`: a person must check them and empty that directory". polaroid never
  deletes it for them: it may have the only copy, also of targets this run does not write, and
  it is not told whether that run was stopped while it moved or after every new target was in. An `old` that is a link or a file is refused too.
  #example("run/door/leftovers.rs", "old_targets_left_in_old_refuse_every_run_until_a_person_empties_it")
  #example("run/door/leftovers.rs", "an_old_that_is_a_link_or_a_file_is_refused")
- *polaroid creates every target file itself, new, and hands it over open* to Polars or to the
  block. It never opens a target that is already there.
- *An old target is never written into: it is moved aside,* file or directory, by a rename of its
  name. So a link at the target is replaced as a link, and the file it points to stays as it was;
  a hard link at the target keeps the old bytes under its other name.
  #example("run/door/links.rs", "a_link_at_the_target_is_replaced_as_a_link_and_what_it_points_to_is_untouched")
  #example("run/door.rs", "a_hard_link_at_the_target_keeps_the_old_bytes_under_its_other_name")
- *A target is replaced whole,* so an old file in a directory target that the new run does not write
  is gone, and a file becomes a directory or a directory a file. *Files beside the targets are not
  touched.*
  #example("run/door.rs", "a_target_is_replaced_whole_and_nothing_beside_it_is_touched")
  #example("run/door.rs", "a_target_that_was_a_file_and_is_now_a_directory_or_the_reverse_is_replaced_whole")

There are two modes, and a run is given one; no pipeline file or setting chooses it.

#snip("../polaroid_run/src/door.rs", item("Mode"))

- *In swap mode each new target is created in `.polaroid_run/new`,* and the output directory is not
  changed while the run works. *A swap run that fails before its end moves nothing:* the output
  directory is as it was, byte for byte, and `new` is removed if it can be; the next run removes
  what is left.
  #example("run/door/modes.rs", "in_swap_mode_a_run_that_fails_before_its_end_leaves_every_old_target")
- *At the end of a swap run every old target is moved aside into `.polaroid_run/old` first, then every
  new one to its place,* and only then is `old` deleted with all in it. *Old targets are deleted
  only by a swap that finished.* If that deleting fails, the fault says that every new target is
  in place and that `.polaroid_run/old` still has the old ones.
- *If a move fails, the moves made are undone in reverse,* the directories made for them are
  removed, and the fault names the writer whose move failed. Then `old` is removed only if it is
  empty. The tests take the write right of a directory, which stops a move into or out of it for
  anyone but root, and are skipped when run as root.
  #example("run/door/modes.rs", "a_swap_that_cannot_move_an_old_target_aside_leaves_everything_as_it_was")
  #example("run/door/modes.rs", "a_final_swap_that_fails_puts_back_every_move_it_made_and_removes_an_empty_old")
- *If a move back fails as well, the fault says so after the first error:* each target that could
  not be put back is left where it is, with what `.polaroid_run/old` has, and that refuses the next
  run until a person acts. No test makes a move back fail: on Linux that needs a second
  program changing the directory during the run.
- *In direct mode the old target is deleted at its place just before the new one is created
  there,* with nothing moved aside, so a direct run leaves nothing in `.polaroid_run/old`. A run that
  fails leaves what it wrote so far: a target it had begun is missing or cut short, and one it had
  not begun is as it was.
  #example("run/door/modes.rs", "in_direct_mode_a_run_that_fails_leaves_what_it_wrote_and_nothing_in_old")
- *In direct mode no old target is deleted before everything that can be known beforehand has
  passed,* the way to every target included. After a deletion only an error of Polars' own `sink`
  call or a failure of the disk can still stop the run before the new target is created.
  #example("run/door/links.rs", "in_direct_mode_a_refusal_known_beforehand_removes_nothing")

=== The directory of a block that writes many files

A `WriteFiles` block's directory is made new and handed to the block as the core's `Directory`, in
which the block creates its files by name.

- *`create` refuses a name that would leave the directory,* by the core's `relative`: an absolute
  name, a `..`, a `:`, and a name that names nothing. "cannot create `../x.txt`: it has a `..`,
  and must be a relative path inside its directory". Any other name is the block's own, even
  `.polaroid_run`.
  #example("run/door/directory.rs", "create_refuses_a_name_that_is_absolute_has_a_dotdot_or_a_colon_or_names_nothing")
- *`create` makes the directories of a name inside the block's directory, through `way`, and creates
  the file new,* so a name used twice is refused.
  #example("run/door/directory.rs", "create_makes_the_directories_of_a_name_and_refuses_a_name_used_twice")

== Files read and written

Before anything is created, a run compares the files its nodes read with its targets, by their
real paths. The check of the core compares them too, but only by their text. Between them they
cover these:

#{
  set par(justify: false)
  table(
    columns: (auto, 1fr),
    stroke: none,
    inset: (x: 6pt, y: 4pt),
    [`check`], [a relative source whose names begin with those of the output directory the file
      names, compared name by name with every target of the pipeline, without the file system. It
      sees no absolute source, no `..`, no link, and no output directory a program opened
      elsewhere],
    [`run`], [every source of the nodes above the frames asked and the writers, relative or
      absolute, made real: a relative one joined to the pipeline's directory, what exists of it
      resolved, links and `..` included, and for a source read as a glob the part from its first
      glob on left as a pattern; a source read as plain text is resolved whole. It is compared
      with the real path of every target of this run],
    [neither], [a hard link to a target under another name, and a file that a block reads without
      naming it in `reads`],
  )
}

- *A run is refused when a file a node reads is a target of the run or lies inside a directory
  target of the run,* also when it does not exist yet or is reached through a link. The fault is
  the reader's, at stage `Run`, and nothing is created, not even the lock: "reads
  `/data/out/rows.csv`, which `save` writes as `rows.csv`". A relative source starts at the
  pipeline's directory, which the pipeline keeps from `check`, so the run compares the file the
  block reads.
  #example("run/sources.rs", "a_source_that_is_a_target_of_the_run_is_refused_by_its_real_path")
  #example("run/sources.rs", "reads_are_compared_before_anything_is_created_also_through_a_link_and_for_a_missing_file")
- *A source with a glob is refused when its pattern matches a target,* name by name and without
  case, as the check matches.
  #example("run/sources.rs", "a_glob_that_matches_a_target_is_refused_and_one_that_does_not_is_fine")
- *A pipeline's directory whose name has `[`, `*` or `?` is compared by its name,* since only the
  path as written is split at its first glob.
  #example("run/sources.rs", "a_pipelines_directory_whose_name_has_glob_characters_is_compared_by_its_name")
- *A source read as plain text is resolved whole,* so a link whose own name has a `[` is followed,
  `in [1].csv` or `ln [k]/rows.csv`, and the fault names the source as written.
  #example("run/sources.rs", "a_link_whose_name_has_a_bracket_is_followed_where_the_source_is_read_as_plain_text")

== Running

`run` is for writing. It is given the pipeline, the frames wanted, the nodes whose targets are
written, the output directory (`Output`) and the mode, and it returns the frames in the order asked,
or one fault. `run_with` is `run` that starts from the rows of kept frames a caller already has,
and calls a function with each level of kept frames it collected, its rows, the time it took and
whether Polars ran it without sharing; it returns the frames, and the same answer for the last
collect. `polaroid run` logs them, and gives it every enabled writer, no frame, no kept rows and
swap mode (@cli). `collect` is for frames alone, as a preview asks: it takes no output directory
and no lock, and touches nothing on disk. It collects the kept frames above its frames as a run
does, then its frames with `checked`, the step each level of kept frames is collected with.
`collect_with` is to `collect` what `run_with` is to `run`, with the same two answers, so a caller
learns in the same way from both whether Polars shared; the editor's session uses it, and
`collect`, `locate` and `run` drop it. It also takes, by frame as the pipeline names it, names of
columns to leave out of a frame asked:
`checked` drops them by name, so Polars never computes them, and checks what comes back against
the rest of the check's columns. A name the frame lacks is ignored, since a disabled plot hands
its input on, and each name is taken as written, never as a pattern. Kept frames
are always collected whole, and a kept frame asked loses only the columns of its answer. It is an
argument and not a third function, so that one path leads from `collect` to `checked`.

#snip("../polaroid_run/src/run.rs", item("run_with"), item("collect"), item("collect_with"), item("checked"))

Each step is a function, and the first fault ends the run. Nothing is touched before everything
that can be known is known:

+ `writings` finds each writer among the pipeline's `writes`. A node asked twice is a fault of
  that node, and so is one that is not there, with the reason: "writes nothing: it is faulty", or
  incomplete, not enabled, missing, or no writer.
+ `led` names each frame wanted as the pipeline does.
+ `clashes` compares the files read with the targets, as the section before says.
+ `plans` asks the pipeline, in one call, for the plans of the frames wanted and of the frame
  each writer writes, with the kept rows given read from their rows, so every fault is found
  before anything is collected. `planned` compares
  the columns Polars plans for each (`collect_schema`) with those the check found, so a source
  whose header, first footer or listing changed since the check is refused here, before the door
  opens: nothing is created and nothing deleted, in either mode. A panic of Polars while it
  resolves a plan is caught, a fault at stage `Panic`. Each level of kept frames and `collect` go
  through the same step.
+ The door opens: it takes the lock, checks the way to every target with nothing made, refuses an
  `old` that is not empty, removes a `new` left by an earlier run, and in swap mode makes it anew.
+ `kept` collects the levels of kept frames above the frames wanted and the writers' frames,
  below the kept rows given, one level after another, and keeps their rows. When there is no
  level, the plans of the step before are the ones collected; when there is one, `plans` asks
  once more, with every kept frame read from its rows.
+ `sinks` hands each sink's plan to Polars' `sink`, with the file the door creates. A fault of
  that call names the sink.
+ `collected` collects every plan in one call, with the streaming engine, so a part that several
  plans share is computed once.
+ `columns` compares the columns of the rows of every frame collected, wanted or for a `write`,
  with those the check found: a block that tells Polars another type than it computes shows it
  only in its rows. A plugin kernel that does so fails already in the collect, since its library
  compares each result with its field (@plugin). A sink's rows are not compared, since Polars
  streams them into its file; a step in the sink's plan that compared each batch would cost the
  sharing of work: with two sinks and a write of one step, Polars computed that step twice.
+ `write` calls each `Write` and `WriteFiles` with its rows, in the order the writers were given.
+ The door finishes as the mode says.

- *The frames come back in the order asked,* a frame asked twice twice, and a writer inside a use
  of a group writes its file like any other.
  #example("run/run.rs", "the_frames_come_back_in_the_order_asked_and_the_targets_are_written")
  #example("run/run/asked.rs", "a_frame_asked_twice_comes_back_twice")
  #example("run/run/asked.rs", "a_writer_inside_a_use_of_a_group_writes_its_file")
- *A writer that writes nothing here, or is asked twice, is a fault of that node,* and nothing is
  written.
  #example("run/run/asked.rs", "a_writer_that_writes_nothing_here_or_is_asked_twice_is_a_fault_of_that_node")
- *A chain of five thousand nodes runs with the streaming engine on a test thread's small stack,*
  2 MiB, a quarter of a main thread's on Linux, so neither the run nor the command line needs a
  thread with a large stack. The test pins that it ends with every row written; its time and
  memory are not pinned.
  #example("run/run/chain.rs", "a_chain_of_five_thousand_nodes_is_run_with_the_streaming_engine_on_a_small_stack")
- *Collecting frames makes nothing on disk,* and works while another run holds the lock.
  #example("run/run/asked.rs", "collecting_frames_makes_nothing_on_disk_and_works_while_a_run_holds_the_lock")
- *Shared work is computed once where Polars shares it, and planned once, in a file with no kept
  frame above what is run.* The plans come from one call of `plans`, so Polars sees the shared
  parts, and the collect is one call. The test counts the rows that pass through a block, and the
  calls of its `plan`. Polars caches only the topmost shared part, so writers at three depths below
  one step compute the step twice; a kept frame on the step computes it once. Kept frames
  plan each node twice ("Kept frames first").
  #example("run/run.rs", "a_part_that_several_frames_share_is_computed_once_and_planned_once")
- *`write` is called once, with all its rows, also when there are none,* and never when the data
  above it failed. The test counts the calls.
  #example("run/run/writes.rs", "write_is_called_once_with_all_its_rows_also_when_there_are_none")
  #example("run/run/writes.rs", "write_is_never_called_when_the_data_above_it_failed")
- *A frame whose columns differ from what the check found is a fault at stage `Columns`* of its
  node, before the first `write` is called: "the run gave the columns n: str, and the check found
  n: i64".
  #example("run/run.rs", "a_frame_whose_columns_differ_from_the_check_is_a_fault_at_stage_columns")
- *A plan whose columns differ from the check's is a fault at stage `Columns` before anything is
  written,* of the node whose frame it is, with the same words: a source with a new column since
  the check gives "the run gave the columns n: str, m: str, and the check found n: str". The old
  target stays, in direct mode too, also when no row would pass.
  #example("builtins/blocks/sinks/columns.rs", "a_sink_of_a_changed_source_is_refused_before_anything_is_written_also_when_no_row_passes", "a_collected_frame_of_a_changed_source_is_refused_before_anything_is_written")
- *A block's lie into a CSV sink is written as it is, and no fault is given:* a block that tells
  Polars that `n` stays `i64` and halves it has `1.5` and `2.5` written into a column the check
  found whole, and the command line ends with status 0 and "wrote …". Parquet refuses such a
  batch itself, a fault of stage `Run` that names no node: "to_arrow() conversion failed: …".
  #example("run/run/sinks.rs", "a_lie_into_a_csv_sink_is_written_as_it_is_and_no_fault_is_given")
  #example("builtins/blocks/sinks/columns.rs", "polars_refuses_at_the_parquet_sink_a_list_divided_into_another_type_than_planned")
- *A plugin kernel's lie is a fault into every sink,* since its library compares each result with
  the kernel's field (@plugin): a fault of stage `Run` that names no node, as every error of
  Polars in the collect is, with the kernel's name and both types in its text: "the plugin failed
  with message: halves returned f64 where its field says i64". The check passes, since the field
  is all a check asks for, and `--locate` names the node.
  #example("library/pipeline/lies.rs", "a_kernel_whose_result_is_not_of_its_fields_type_is_a_fault_naming_it_into_any_sink")
- *Two sinks and a write of one step run that step once,* and nothing in a sink's plan may change
  that.
  #example("run/run/sinks.rs", "two_sinks_and_a_write_of_one_step_run_that_step_once")
- *An error of Polars in the collect is a fault of stage `Run` that names no node and carries
  Polars' text,*
  since Polars does not say which plan failed. A panic in the collect is caught, as a fault at
  stage `Panic`. A fault of polaroid's own file work names the node whose target it was.
  #example("run/run.rs", "an_error_or_panic_of_polars_names_no_node_and_a_fault_of_a_target_names_its_writer")
- *A failed run in swap mode leaves every old target byte for byte, and nothing in `.polaroid_run` but
  the lock, and the log if the command line opened one,* and the editor's `logs`,
  whether it failed in the collect or in a `write`, within the limits said at the top.
  #example("run/run/failed.rs", "a_swap_run_that_fails_in_the_collect_or_in_a_write_leaves_every_old_target")
- *A failed run in direct mode leaves what it wrote:* a sink's target was created before the
  collect, so it has what Polars wrote; a `write` that refused leaves its new file empty, and a
  `WriteFiles` that refused leaves its directory empty or with the files made so far, since the
  earlier directory is deleted before `write` is called.
  #example("run/run/failed.rs", "a_direct_run_that_fails_in_a_write_leaves_what_it_wrote")

=== Kept frames first

A kept frame is a frame the file names in `keep`, and the model of kept frames and stops is
stated once, in @core, "Kept frames". The run keeps nothing by itself: it asks the pipeline for
the `levels` of the kept frames above the frames wanted and the writers' frames, below the kept
rows it was given. Each level is collected by `checked`, as `collect` collects its frames:
planned with `plans_with` on the rows kept so far, one streaming collect, and the check of the columns; its rows are then kept. The
last collect is the run as before, planned with `plans_with` on every kept frame.

#snip("../polaroid_run/src/run/kept.rs", item("kept"))

*A file with kept frames plans each node twice:* once to find every fault before anything is
collected, and once from the kept rows, in its level or in the last step. A node above a kept
frame that a reader below it also reads is planned three times, and computed twice (@core, "Kept
frames"). A block whose `plan` reads a file pays each time: `read_excel` opens the workbook and
reads its header, and `each_file` lists its files. A part read around a kept frame reads its files
again, so a file changed during the run can be read as it is then.

- *A heavy step that two shared parts read runs once when it is kept,* where it runs twice
  without, and the files written have the same rows.
  #example("run/run/kept.rs", "a_heavy_step_that_two_shared_parts_read_runs_once_when_kept_and_writes_the_same_rows")
- *Kept frames are collected level by level, each once; two kept frames of one level are one
  collect,* and a frame a writer reads directly is written from its rows.
  #example("run/run/kept.rs", "three_kept_frames_in_a_chain_are_collected_in_three_levels_each_once", "two_kept_frames_in_one_level_are_collected_together", "a_kept_frame_that_a_writer_reads_directly_is_written_from_its_rows")
- *A kept frame above no writer and no frame wanted is not collected,* and a file with no kept
  frame above them runs in one collect, exactly as before.
  #example("run/run/kept.rs", "a_kept_frame_above_no_writer_is_not_collected")
- *`collect` collects the kept frames above its frames first, as a run does,* so a kept frame that
  two frames asked read is computed once.
  #example("run/run/kept.rs", "collect_computes_a_kept_frame_above_two_frames_asked_once")
- *Kept rows a caller gives `run_with` or `collect_with` are read and not computed:* nothing
  above them is planned or collected, in the first plan before the door opens too, and the
  function is called only for the levels collected. A run given the rows of an earlier run writes
  what it writes without them. The keys are frames as the pipeline names them, and rows whose
  columns are not the check's are refused, as `plans_with` refuses them (@core, "Kept frames").
  The command line gives none.
  #example("run/run/kept/given.rs", "a_collect_given_kept_rows_computes_and_plans_nothing_above_them", "a_run_given_kept_rows_writes_what_it_writes_without_them_and_computes_nothing_above", "each_is_called_only_for_the_levels_collected")
- *A frame asked with a column left out is collected without it, and Polars never computes it,*
  so a step that would panic over it does not run; a name the frame lacks is ignored; what comes
  back is checked against the rest of the check's columns. A kept frame is collected whole for what
  is below it, and is not kept where it is itself asked less a column: it is then collected with
  the rest, so that a ticked plot draws no picture, and what reads it is planned through it. When
  another frame of the same collect needs the column, Polars computes it for that frame, and its
  fault fails the collect; asked alone, the frame gets its rows.
  #example("run/run/without.rs", "a_frame_asked_without_a_column_is_collected_without_it_and_never_computes_it", "a_column_left_out_that_the_frame_lacks_is_ignored", "the_columns_of_a_frame_asked_without_some_are_checked_against_the_rest", "a_kept_frame_is_collected_whole_for_what_is_below_it_and_not_kept_when_asked_less_a_column", "a_frame_asked_without_a_column_fails_with_another_frame_of_the_same_collect_that_needs_it")
- *The lock is taken before the first level and released only at the end,* so a second run into the
  same output directory, started while a level is collected, is refused.
  #example("run/run/kept/failed.rs", "a_second_run_into_the_output_directory_is_refused_while_a_level_is_collected")
- *A level that fails creates no target and deletes none,* in swap mode and in direct mode, since
  sinks are made in the last step only. Its fault says which kept frames were being collected:
  "collecting the kept frames 'source/frame': …".
  #example("run/run/kept/failed.rs", "a_failed_level_creates_no_target_and_leaves_the_output_directory_as_it_was")
- *A level whose columns differ from the check's is refused at stage `Columns`* of its node, with
  its kept frames named: "collecting the kept frames 'lies/frame': the run gave the columns n: str,
  and the check found n: i64". Without the kept frame, a CSV sink of the same frame writes
  the text, as a lie into a CSV sink is written.
  #example("run/run/kept/failed.rs", "a_level_whose_columns_differ_from_the_check_is_refused_with_its_kept_frames_named")
- *The rules of a kept frame hold here as in the core:* its readers share one sample, and nothing
  below it is pushed above it, so a step above it computes every row.
  #example("run/run/kept.rs", "an_unseeded_sample_above_a_kept_frame_is_one_draw_for_its_readers", "a_filter_below_a_kept_frame_is_not_pushed_above_it")
- *Kept frames that read one part above them that is not kept are promised no common draw of
  it:* kept frames in two levels compute it once in each, and both outputs of a split kept in one
  level below an unseeded draw got two draws from one collect, since Polars computed the draw for
  each output.
  #example("run/run/kept.rs", "kept_frames_in_two_levels_compute_a_part_above_them_that_is_not_kept_twice", "kept_frames_in_one_level_can_see_two_draws_of_a_part_above_them_that_is_not_kept")
- *Kept rows stay until the run ends,* in memory together with what the last
  collect needs; a frame too large for memory ends the process, with no fault to give.
- *Polars' panic while planning is met in each level alone:* a level that panics is collected
  again without common-subplan elimination, and the other levels still share their common parts.
  #example("run/run/kept/failed.rs", "polars_panicking_while_it_plans_a_level_collects_that_level_again_and_says_so")

#note(kind: "Polars 0.55.2")[
  Polars' optimizer panics while it plans some shared plans: "internal error: entered unreachable
  code". The plainest pipeline does it: a split whose two frames are wanted, one of them read
  twice. When the collect panics and planning alone panics as well, the collect runs once more
  without common-subplan elimination, and the shared parts are then computed once for each plan
  that reads them. Nothing ran before the planning panicked, so no sink had taken its file yet.
  `streamed` returns `true` beside the rows when it collected again, so that a run that computed
  more than it would have is said; the rows are the same.
  #example("run/run/optimizer.rs", "polars_panics_while_it_plans_a_split_read_three_times_and_the_run_collects_again", "a_collect_that_polars_ran_without_sharing_says_so_and_an_ordinary_one_does_not", "collect_with_says_when_polars_ran_without_sharing_as_run_with_does")
]

== Finding the node that failed

Polars does not say which plan of a collect failed, so a failed run's fault of Polars names no
node. A caller who wants to know asks `locate` afterwards, with the same frames and writers, as
`polaroid run --locate` does (@cli), and a worker of the window (@work).

#snip("../polaroid_run/src/locate.rs", item("locate", body: false))

- *`locate` collects, one node at a time in the pipeline's order, the frames of the nodes above
  what was asked, and returns the fault of the first node that fails alone,* with Polars' text.
  Each frame of a node that is asked or read above is tried, also where the node has several
  outputs. It collects through the same function as
  `run`, so the optimizer's panic is met the same way.
  #example("run/locate.rs", "locate_names_the_first_node_that_fails_alone")
  #example("run/locate.rs", "locate_returns_the_first_of_several_failing_nodes_and_writes_nothing")
- *`locate` writes nothing, and keeps no rows but those of kept frames:* each other frame runs to
  its end into `sink_batches` with a callback that drops every batch. The frame of a sink's node
  runs
  as any other, is not sunk into its file, and no `write` is called. It does not open the output
  directory.
- *`locate` collects the kept frames it passes, as a run does:* a kept frame is collected at its
  node's turn by `checked`, as a run collects a level, and its rows are kept until `locate`
  returns. Each node is planned at its turn with `plans_with` on the rows kept so far, so nothing
  above a kept frame is computed again. A fault while a kept frame is collected, or rows whose
  columns differ from the check's, name its node.
  #example("run/locate.rs", "locating_below_a_kept_frame_computes_its_node_once", "locate_names_a_kept_frame_whose_rows_differ_from_the_check", "locate_names_a_fault_below_a_kept_frame_from_its_kept_rows")
- *When no node fails alone, `locate` returns nothing,* as after a run that failed in a `write` or
  in polaroid's own file work, whose fault already names its node.
  #example("run/locate.rs", "locate_returns_nothing_when_no_node_fails_alone")
- *It costs a run for each node.* Polars remembers nothing between two collects, so each node's
  frames compute everything above them again, up to a kept frame: a chain of `n` nodes is computed
  about `n` times. Every block's `plan` above a node, up to a kept frame, runs again at that node's
  turn: about `n²/2` calls for a chain, cheap next to the collects, unless a `plan` reads a file as
  `read_excel` does. The callback costs one hop to a blocking thread for each batch, and has one
  batch at a time.
- *It keeps its search in order.* A search that halves the order was measured and not taken: it
  was faster when the failure is late, up to eight times slower when it is early in a wide
  pipeline, and it could name the wrong node.
