// The chapter of the session: the rows of the file's kept frames, kept between edits while current.
#import "figures.typ": *

= The session <session>

The crate `polaroid_session` is the editor's memory of rows. It keeps the rows of the frames the
file names in `keep`, the one kind of keeping (@core, "Kept frames"), from one preview to the
next, while nothing they were computed from changed. So an edit costs only what lies below the
nearest kept frame that is still current. It uses the core and the runner, and nothing of the
window. It has no thread of its own: the worker of a window holds one session in its child process
(@work).

#snip("../polaroid_session/src/lib.rs", item("Session"), item("preview", body: false), item("kept", body: false), item("clear", body: false), item("size", body: false))

*What it promises.* A preview answers each frame asked, in the order asked, as `collect` would
answer it with the same kept frames: a kept frame that is current is answered from its rows, and
the rest are collected by the runner's `collect_with` from the current kept rows, so nothing above
them is planned or computed. *A fault stays with the frames it belongs to:* when the collect of
more than one frame fails, each of those frames is collected again alone from the kept rows, so
every frame that can be computed gets its rows and each fault lands on the frames it comes from.
That costs one collect per frame, and only after a failure; a kept frame that fails is collected
again for each frame asked below it, since the runner does not say which level failed. The kept frames
of the levels that passed before the fault stay, since their records were taken as for any
collect, and a level that failed keeps nothing. The second answer says whether Polars ran any of
the collects whose levels or frames came back without sharing, which `polaroid run` logs and
the editor does not show; a collect that failed tells nothing. Losing the session, by
`clear` or a new one, costs time and never a wrong answer. A frame asked twice is answered twice
and collected once.

*Columns left out.* `preview` takes, by frame as the pipeline names it, names of columns that the
runner's `collect_with` leaves out (@run): the window asks the frame of a plot without `plot`, so
Polars draws no picture for it; a caller that leaves nothing out gives an empty map. A kept frame
that is asked less a column is not kept by that preview, as the runner collects it (@run): it is
computed with the rest, so ticking a plot draws no picture, and what reads it below is planned
through it. One that the session holds whole from before answers less those columns, so an
answer is the same whether its frame is kept or not. When a frame below the plot, asked in the same preview,
needs the pictures and one cannot be drawn, the collect fails and each frame is collected alone,
so the plot's frame still gets its rows.

*"Current", exactly.* A kept frame's rows are kept with a record taken *before* they were
collected: every node `upstream` returns for the frame's node, each with its id, its `Checked`
(its block, inputs, `enabled` and state), its args with every name, hole and kernel resolved, as
written text and not as JSON, since a block may read the order of an object's keys, which JSON
equality ignores, and the stamps of the files its block reads; and the frames the file keeps
among those nodes. At the start of each preview the session sees every node above the kept frames
it has and above the frames asked, each once: its args are written and its files stamped one
time, and every record of that preview shares the result. It keeps a frame only when the file
still keeps it, its record equals the one taken now, and its rows have the columns the check
finds now. Everything else is dropped, and its rows are freed then, at the next preview, not at
the edit. A frame the file keeps that the session has no rows of, and that no frame asked reads,
is not looked at. Nothing is hashed or signed: a rename above, a node changed and changed back, or a file touched without a
change costs one computation, never a stale answer.

*One draw is promised only to the readers of one kept frame,* as a run promises it (@core, "Kept
frames"). A kept frame is computed when it is asked and not current, alone with whatever else
that preview needs, so two kept frames below one unseeded draw that is not kept can come from two
draws, as they can in one run. The remedy is to keep the part they share.

*A stamp* is, for each read of a block, the files Polars reads: for a glob, every file it matches
by the same `glob` crate Polars lists them with, after the pipeline's directory joined as the core
joins it; for a plain path, the file, or every file below a directory. On Unix each file is its
path, its size, its modified time, its device and inode, and its change time, which a write, a
rename over it or a link retargeted always moves and no program can set; elsewhere it is its path,
its size and its modified time alone. A missing path is its error. *A file not modified at least
two seconds before the stamp has no stamp, and a kept frame below it is not kept,* so a file
written twice within one tick of the clock that stamps modified times, or the two seconds of FAT,
is never taken as unchanged. A modified time later than the stamp counts as just now, so a file
written while the stamp is taken, or dated ahead by the clock of a server, is not kept either
until that time has passed. That costs a computation at every preview within two seconds of a
write, so a source that is written continuously is never kept. Links are followed, and a link that
loops is not guarded against. The contents are never read.

#snip("../polaroid_session/src/stamp.rs", item("Stamp"), item("stamp", body: false))

- *A second preview with no edit computes nothing above its kept frames,* and an edit below a
  kept frame computes only below it; an edit above computes it again.
  #example("session/preview.rs", "a_second_preview_with_no_edit_computes_nothing_above_its_kept_frames", "an_edit_below_a_kept_frame_computes_only_below_it", "an_edit_above_a_kept_frame_computes_it_again")
- *A frame both kept and asked is answered from its rows with no collect,* as the same
  `DataFrame`, whose buffers the worker's reader shares while it answers pages to the window
  (@work).
  #example("session/preview.rs", "a_frame_both_kept_and_asked_is_answered_from_its_rows_with_no_collect")
- *Only the frames the file keeps are kept.* A frame asked and not kept is collected again at every
  preview, from the kept rows above it; a frame taken out of `keep` is dropped, and computed again
  when it is put back.
  #example("session/preview.rs", "only_the_frames_the_file_keeps_are_kept", "a_frame_taken_out_of_keep_is_dropped_and_computed_again_when_put_back")
- *A preview gives what `collect` gives with the same kept frames,* and a kept frame keeps one
  draw of an unseeded sample until something above it changes.
  #example("session/preview.rs", "a_preview_gives_what_collect_gives_with_the_same_kept_frames", "a_kept_frame_keeps_one_draw_until_something_above_it_changes")
- *A failed preview keeps the kept frames of the levels that passed,* and a frame without columns
  is answered with its fault and stops no other.
  #example("session/preview.rs", "a_failed_preview_keeps_the_kept_frames_of_the_levels_that_passed", "a_frame_without_columns_is_answered_with_its_fault_and_stops_no_other")
- *A fault of one frame asked stays with it, and the others get their rows;* a fault of a kept
  frame lands on every frame below it and nothing of it is kept; a kept frame collected before a
  fault stays current and serves the frames collected alone; and frames are collected alone only
  after a fault of a collect of more than one, a frame asked twice once.
  #example("session/faults.rs", "a_fault_of_one_frame_asked_stays_with_it_and_the_others_get_their_rows", "a_fault_of_a_kept_frame_lands_on_every_frame_below_it_and_nothing_of_it_is_kept", "a_kept_frame_collected_before_a_fault_stays_current_and_serves_the_frames_collected_alone", "frames_are_collected_alone_only_after_a_fault_of_more_than_one", "a_frame_asked_twice_is_answered_twice_and_collected_alone_once_after_a_fault")
- *A preview without a column leaves it out of each answer, and keeps no kept frame that is asked
  less it;* a frame
  left out of its column gets its rows where a frame beside it that needs the column fails.
  #example("session/without.rs", "a_preview_leaves_a_column_out_and_keeps_no_kept_frame_that_is_asked_less_it", "a_frame_left_out_of_its_column_gets_its_rows_where_a_frame_beside_it_that_needs_it_fails")
- *`kept` gives the rows of each kept frame, as the newest preview left them,* for a caller that
  plans from them itself: the writers of a Run, and the small queries that tell a form what a
  column holds (@work).
  #example("session/preview.rs", "kept_gives_the_rows_of_each_kept_frame_as_the_newest_preview_left_them")
- *`clear` drops every kept frame, and `size` sums what Polars estimates of each:* the worker
  clears when a file is opened with other plugins, and the window shows the size beside Clear. Two
  kept frames that share buffers may be counted twice.
  #example("session/preview.rs", "clear_drops_every_kept_frame", "size_is_the_sum_of_what_polars_estimates", "a_preview_that_polars_ran_without_sharing_says_so_and_an_ordinary_one_does_not")
- *Each thing a kept frame's rows could go stale behind makes it not current:* a file changed,
  replaced by one of the same size, touched, or written just now; a node above changed and changed
  back; a group, or a kernel that now makes another expression under its name; a block with other
  columns under the same name; one of two sources; a frame put into `keep` above it; the same file
  name read from another pipeline directory; a file a glob matches that comes or goes, and not
  another; a file added below a directory, which is current until then; a table whose columns
  are only reordered; and, on Unix, a file renamed over, or a link retargeted, to one of the same
  size and modified time. A file modified in the future is never current.
  #example("session/files.rs", "a_changed_file_makes_every_frame_below_it_not_current", "a_file_replaced_by_one_of_the_same_size_is_not_current", "a_file_touched_without_a_change_is_computed_again", "a_file_modified_within_two_seconds_is_never_current", "of_two_sources_one_changed_computes_again_only_what_reads_it", "the_same_file_read_from_another_pipeline_directory_is_not_current", "a_glob_source_is_current_until_a_file_it_matches_comes_or_goes", "a_directory_source_is_current_until_a_file_is_added_below_it", "a_file_renamed_over_by_one_of_the_same_size_and_modified_time_is_not_current", "a_link_retargeted_to_a_file_or_directory_of_the_same_sizes_and_times_is_not_current", "a_file_modified_in_the_future_is_never_current")
  #example("session/changes.rs", "a_node_above_changed_and_changed_back_gives_the_rows_of_each_state", "a_changed_group_makes_the_frames_below_its_uses_not_current", "a_kernel_that_makes_another_expression_under_its_name_makes_its_readers_not_current", "a_block_with_other_columns_under_the_same_name_is_computed_again", "a_frame_put_into_keep_above_a_kept_frame_makes_it_computed_again", "a_table_whose_columns_are_reordered_above_a_kept_frame_that_takes_the_first_is_computed_again")
- *The readers of a kept frame see one draw while it is current;* two kept frames below one draw,
  asked in two previews, come from two draws.
  #example("session/draws.rs", "the_readers_of_a_kept_frame_see_one_draw_while_it_is_current", "two_kept_frames_below_one_draw_asked_in_two_previews_come_from_two_draws")

*Measured once* (2026-12-08, debug profile, Polars at full optimisation, this machine), before
the record was shared by a preview: a preview with nothing changed, of a kept frame over a
directory of 500 small files, took about 1.0 ms, nearly all of it the stamp, and over a glob of
them about 1.1 ms; over a CSV of 100,000 rows with a kept heavy step, a preview after an edit
below the step took about 0.5 ms with the session and 38 ms without.

*What it does not see, and what it leaves to others.*
- A block's code under the same name and with the same columns, such as a plugin replaced while
  an editor runs: an editor must clear the session when its plugins change.
- A file a block reads and does not name in `reads`; and, off Unix only, a file rewritten in place
  with the same size and the same modified time more than two seconds after its last change.
- Stopping a collect: the window ends the worker's process, and every kept frame goes with it.
  Stopped nodes are the window's too: it asks no frame of one. `locate` does not use the
  session's rows.
