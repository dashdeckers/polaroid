// The chapter of the worker: what a window asks of a pipeline, and how the answers travel.
#import "figures.typ": *

= The worker <work>

A window works nothing out of data. It asks, and a worker answers: what a file's plugins bring,
what a check finds, the rows of a frame, a picture. The crate `polaroid_work` is those questions
and answers as plain data, the bytes they travel as, and the worker itself. This chapter grows
with the crate; so far a worker opens a file's surroundings, checks and tries, and collects
nothing yet.

#snip("../polaroid_work/src/lib.rs", part("pub use"))

== Questions and answers

#snip("../polaroid_work/src/ask.rs", item("Ask"), item("Want"), item("Fact"))
#snip("../polaroid_work/src/answer.rs", item("Answer"), item("Head"), item("Rows"))
#snip("../polaroid_work/src/check.rs", item("Check"), item("Found"), item("Detail"))

A question holds the file by pointer, so making one copies nothing. A check and a collect name
the `revision` of the file they are of, and the answer brings it back, so an answer that comes
late is known for what it is. Rows stay with the worker: a table asks for the page it shows, so a
frame of ten million rows costs a window what one page costs.

- *A question crosses the wire as it was asked, with the file it holds.*
  #example("work/wire.rs", "a_question_crosses_the_wire_as_it_was_asked_with_the_file_it_holds")
- *An answer is plain data, and a check crosses with each node's state.*
  #example("work/wire.rs", "an_answer_is_plain_data_and_a_check_crosses_with_each_node_s_state")

== The wire

#snip(
  "../polaroid_work/src/wire.rs",
  item("Message"),
  item("send", body: false),
  item("receive", body: false),
)

A message is a length of eight bytes, little endian, then its parts, each after its own length:
its head as JSON, and the rows it carries as Arrow IPC. Only a page of rows carries rows.

- *Rows travel beside their answer as Arrow, and arrive as they were.* The head is JSON without
  them, so a frame is never written as text.
  #example("work/wire.rs", "rows_travel_beside_their_answer_as_arrow_and_arrive_as_they_were")
- *Messages follow one another, and a stream that ends between two ends them:* `receive` returns
  none, which is how a worker learns that the window is gone, and a window that a worker is.
  #example("work/wire.rs", "messages_follow_one_another_and_a_stream_that_ends_between_two_ends_them")
- *A message cut short, and rows where none belong, are refused with what is wrong.*
  #example("work/wire.rs", "a_message_cut_short_and_rows_where_none_belong_are_refused_with_what_is_wrong")

== A worker

#snip("../polaroid_work/src/worker.rs", item("Worker"), item("new", body: false), item("answer"))

A worker is one plain value with one method, so a test calls it with no process and no thread of
its own. It is made over the program's blocks and the user's directories, as the command line is
(@cli), and until a file is opened it stands as one opened on no file with no plugin.

== Opening a file

#snip("../polaroid_work/src/known.rs", item("Known"), item("Offer"), item("Library"), item("Standing"))
#snip("../polaroid_work/src/checker.rs", item("open"))

`Open` decides the plugins of a file by the one rule the command line has, `plugins` of the
library crate (@library), on a registry made anew, so what an earlier file brought is gone. The
answer is all a menu and a form need, and it is the only time schemas cross.

- *An opened worker knows each block's ports and schema, and the groups of the user's plugins.* A
  plugin that brings no kernel is still listed among the kernels, with why none of its name can
  be called.
  #example("work/open.rs", "an_opened_worker_knows_each_block_s_ports_and_schema_and_the_groups_of_the_user_s_plugins")
- *A plugin beside the file waits for a person, and loads once `allow` names it.*
  #example("work/open.rs", "a_plugin_beside_the_file_waits_for_a_person_and_loads_once_allow_names_it")
- *A name in `allow` that is no plugin beside the file refuses the open,* with the command
  line's sentence, and the worker stands as it stood.
  #example("work/open.rs", "a_name_in_allow_that_is_no_plugin_beside_the_file_refuses_the_open")
- *A file never saved opens with the plugins of the user alone:* it has no directory to have
  plugins beside it.
  #example("work/open.rs", "a_file_never_saved_opens_with_the_plugins_of_the_user_alone")
- *A worker with no user directory opens with the program's blocks, and says why it has no
  plugin.*
  #example("work/open.rs", "a_worker_with_no_user_directory_opens_with_the_program_s_blocks_and_says_why_it_has_no_plugin")

== A check as data

#snip("../polaroid_work/src/check.rs", item("of", body: false))

`Check` is the core's pipeline (@core) without its plans: the same faults and the same `State`,
small however large the file is, since columns and resolved args are sent only of the nodes a
window shows. A node's ports are not in it: a window reads them from `Known` and the file, as it
must before the first check has come.

- *A check tells how each node stands, what it reads, and which nodes write.*
  #example("work/check.rs", "a_check_tells_how_each_node_stands_what_it_reads_and_which_nodes_write")
- *A check gives the columns and resolved args of the nodes shown, and of no other.* The columns
  an input reads are given by the input's place, since an input and an output may share a name.
  #example("work/check.rs", "a_check_gives_the_columns_and_resolved_args_of_the_nodes_shown_and_of_no_other")
- *A check gives the holes of each group and of each named expression,* each as the schema of an
  object, which is what a form of a card of a group and of a call is walked from (@form).
  #example("work/check.rs", "a_check_gives_the_holes_of_each_group_and_of_each_named_expression")
- *A try answers with its ticket and every fault of the document tried.* A drop is tried on a
  document that is not the file, so its answer has no revision and nothing of it is kept.
  #example("work/check.rs", "a_try_answers_with_its_ticket_and_every_fault_of_the_document_tried")
- *A relative source starts at the directory of the file opened,* as it does for `polaroid run`.
  #example("work/check.rs", "a_relative_source_starts_at_the_directory_of_the_file_opened")
