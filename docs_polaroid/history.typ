// The chapter of the history: the checkpoints of a pipeline file, and the files that keep them.
#import "figures.typ": *

= The history of a file <history>

The crate `polaroid_history` keeps versions of a pipeline file that a person set down to come back
to. It stands on the core alone, for the `Document` it keeps, and draws nothing: the editor's
panel is `polaroid_gui`'s (@gui-history).

One word for each thing:

- a *checkpoint* is the pipeline as it was once, with what a person said of it and when;
- a *branch* is a name at the end of a line of checkpoints, and moves on as the next one is set;
- a *label* is a name that stays on its checkpoint;
- *here* is the checkpoint that a window stands on: the next one stands on it.

#snip("../polaroid_history/src/store.rs", item("Checkpoint"), item("Store"))
#snip("../polaroid_history/src/history.rs", item("History"))

It is no git, and needs none: a pipeline is one file, a checkpoint keeps it whole, and nothing is
merged. A person who has the pipeline file in a repository of their own finds its history ignored
there.

== Checkpoints

#snip(
  "../polaroid_history/src/history.rs",
  item("open", body: false),
  item("checkpoints", body: false),
  item("document", body: false),
  item("go"),
  item("rest"),
)
#snip("../polaroid_history/src/history.rs", item("set"))

- *A file without a history opens an empty one, and nothing is written.*
  #example("history/set.rs", "a_file_without_a_history_opens_an_empty_one_and_nothing_is_written")
- *A checkpoint gives back the pipeline as it was,* to the last digit of a number and the order of
  its fields.
  #example("history/set.rs", "a_checkpoint_gives_back_the_pipeline_as_it_was")
- *The first checkpoint begins `main`, and each one set at its end moves it.*
  #snip("../polaroid_history/src/store.rs", item("moves"))
  #example("history/set.rs", "the_first_checkpoint_begins_main_and_each_one_set_at_its_end_moves_it")
- *Going to a checkpoint gives its pipeline and writes nothing.*
  #example("history/set.rs", "going_to_a_checkpoint_gives_its_pipeline_and_writes_nothing")
- *A checkpoint set where no branch ends begins one with a free number:* `branch-1`, `branch-2`.
  #example("history/set.rs", "a_checkpoint_set_where_no_branch_ends_begins_one_with_a_free_number")
- *The next window stands where a window rested last.* The editor rests with each Save, so the
  next window stands on the checkpoint that the file on the disk came from.
  #example("history/set.rs", "the_next_window_stands_where_a_window_rested_last")

== Names

#snip(
  "../polaroid_history/src/history.rs",
  item("begin_branch"),
  item("rename_branch", body: false),
  item("add_label", body: false),
  item("remove_label"),
)

- *The next checkpoint moves the branch that was begun where the window stands.* One begun
  elsewhere waits there.
  #example("history/names.rs", "the_next_checkpoint_moves_the_branch_that_was_begun_where_the_window_stands")
- *The next window goes on with the branch that was begun where it stands.*
  #example("history/names.rs", "the_next_window_goes_on_with_the_branch_that_was_begun_where_it_stands")
- *A window goes on with its branch, whichever another one begins.*
  #example("history/names.rs", "a_window_goes_on_with_its_branch_whichever_another_one_begins")
- *Whoever comes to a checkpoint goes on with the newest branch that ends there.*
  #example("history/names.rs", "whoever_comes_to_a_checkpoint_goes_on_with_the_newest_branch_that_ends_there")
- *A branch is renamed, and stays the one that the window moves.*
  #example("history/names.rs", "a_branch_is_renamed_and_stays_the_one_that_the_window_moves")
- *A name that is empty or taken is refused, and changes nothing.* A branch and a label may be
  called the same.
  #example("history/names.rs", "a_name_that_is_empty_or_taken_is_refused_and_changes_nothing")
- *A label stays on its checkpoint, and what only it led to begins a branch without it.* So taking
  a label off never deletes a checkpoint.
  #example("history/names.rs", "a_label_stays_on_its_checkpoint_and_what_only_it_led_to_begins_a_branch_without_it")

== Deleting

#snip("../polaroid_history/src/history.rs", item("delete_branch"))
#snip("../polaroid_history/src/history.rs", item("delete"))
#snip("../polaroid_history/src/store.rs", item("settle"))

- *A branch that is deleted takes along what nothing else leads to:* the checkpoints that stand
  under no other branch and no label.
  #example("history/delete.rs", "a_branch_that_is_deleted_takes_along_what_nothing_else_leads_to")
- *Neither the one branch where the window stands nor what it stands on goes:* that branch is not
  deleted, and the checkpoint here stays when another one is.
  #example("history/delete.rs", "neither_the_one_branch_where_the_window_stands_nor_what_it_stands_on_goes")
- *What stood on a deleted checkpoint stands on its parent,* and a branch that ended at it ends
  there. The branches that end at a first one go with it, as it has no parent.
  #example("history/delete.rs", "what_stood_on_a_deleted_checkpoint_stands_on_its_parent")
- *A label goes with its checkpoint, and what only it led to begins a branch.*
  #example("history/delete.rs", "a_label_goes_with_its_checkpoint_and_what_only_it_led_to_begins_a_branch")
- *The next window stands on the nearest checkpoint that is left.* The history remembers what each
  deleted one stood on, so whoever stood on it finds the way down: the next window, another one that
  is open, and a step of undo (@gui-history).
  #snip("../polaroid_history/src/store.rs", item("nearest"))
  #example("history/delete.rs", "the_next_window_stands_on_the_nearest_checkpoint_that_is_left")
- *A deleted checkpoint is gone from the archive, and its number is not given again.*
  #example("history/delete.rs", "a_deleted_checkpoint_is_gone_from_the_archive_and_its_number_is_not_given_again")

== The files <history-files>

#snip("../polaroid_history/src/file.rs", item("lock"), item("change"))
#snip("../polaroid_history/src/file.rs", item("put"))
#snip("../polaroid_history/src/file.rs", item("bytes"), item("unpack"))

The history of `plant.json` lies in `plant.json.history` beside it. `history.zip` in there is an
ordinary archive, which any program that unpacks one opens: `history-1.json` is the list of the
checkpoints, and `<number>.json` the pipeline of each, as Save writes it. A person gets at every
version without polaroid.

- *A history is an ordinary archive of pipeline files in a directory beside its own.* A
  `.gitignore` in the directory keeps it out of a repository, and `lock` stays, empty.
  #example("history/disk.rs", "a_history_is_an_ordinary_archive_of_pipeline_files_in_a_directory_beside_its_own")
- *A history of this form reads, and a pipeline in it that does not is of another version* of
  polaroid. No version brings a checkpoint up to its own: each stays as it was set.
  #example("history/disk.rs", "a_history_of_this_form_reads_and_a_pipeline_that_does_not_is_of_another_version")
- *A change that cannot be written leaves the history as it was.* The archive is written whole into
  `new`, flushed to the disk and renamed over the one before, so a program that is killed and a
  loss of power leave the one or the other.
  #example("history/disk.rs", "a_change_that_cannot_be_written_leaves_the_history_as_it_was")
- *A Save while the archive is away puts no empty one in its place,* as a program that syncs the
  directory may take it away for a moment.
  #example("history/disk.rs", "a_save_while_the_archive_is_away_puts_no_empty_one_in_its_place")
- *A wrong bit never gives another pipeline than the one that was set.* The list and the archive
  each have the checksum of every pipeline, and the two have to agree.
  #example("history/disk.rs", "a_wrong_bit_never_gives_another_pipeline_than_the_one_that_was_set")
- *A damaged checkpoint costs itself alone, and the next one is set beside it.* The next change
  leaves out what does not read any more, so a person who wants to rescue it copies the directory
  first.
  #example("history/disk.rs", "a_damaged_checkpoint_costs_itself_alone_and_the_next_one_is_set_beside_it")
- *A history that does not read is refused and stays,* so the one of a later polaroid is not
  written over. Once a person moves it away, the next checkpoint begins another one.
  #example("history/disk.rs", "a_history_that_does_not_read_is_refused_and_stays")
- *A link where a file of the history belongs is refused and not followed.*
  #example("history/disk.rs", "a_link_where_a_file_of_the_history_belongs_is_refused_and_not_followed")
- *Who may not read the pipeline file may not read its history,* on a system with such
  permissions: each change gives the archive those of the pipeline file, but not its group. A file
  that is closed to others later closes its history with the next change.
  #example("history/disk.rs", "who_may_not_read_the_pipeline_file_may_not_read_its_history")

Every change copies the archive, packed as it is, so a change costs more the longer the history
is. A link to a pipeline file has a history of its own, beside the link.

== More than one window

Each change takes the lock, reads the history again and writes it, so windows change it one after
the other. Where a window stands is its own.

- *Each window has a place of its own and changes the one history.*
  #example("history/windows.rs", "each_window_has_a_place_of_its_own_and_changes_the_one_history")
- *A window that was left behind begins a branch,* as another one moved its branch on.
  #example("history/windows.rs", "a_window_that_was_left_behind_begins_a_branch")
- *A branch that another window moved on is not deleted,* as this one did not show where it leads
  now.
  #example("history/windows.rs", "a_branch_that_another_window_moved_on_is_not_deleted")
- *A window whose checkpoint another deleted stands on the nearest one that is left.*
  #example("history/windows.rs", "a_window_whose_checkpoint_another_deleted_stands_on_the_nearest_one_that_is_left")
- *The checkpoints that many windows set at once are all kept.*
  #example("history/windows.rs", "the_checkpoints_that_many_windows_set_at_once_are_all_kept")
- *After any change a name leads to each checkpoint, and each has its pipeline,* whatever was
  changed before and in which order.
  #example("history/walk.rs", "after_any_change_a_name_leads_to_each_checkpoint_and_each_has_its_pipeline")
