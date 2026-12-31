// The chapter of the worker: what a window asks of a pipeline, and how the answers travel.
#import "figures.typ": *

= The worker <work>

A window works nothing out of data. It asks, and a worker answers: what a file's plugins bring,
what a check finds, the rows of a frame, a picture. The crate `polaroid_work` is those questions
and answers as plain data, the bytes they travel as, the worker itself, and the child process a
window keeps it in.

#snip("../polaroid_work/src/lib.rs", part("pub use"))

== Questions and answers

#snip("../polaroid_work/src/ask.rs", item("Ask"), item("Want"), item("Fact"))
#snip("../polaroid_work/src/answer.rs", item("Answer"), item("Head"), item("Rows"))
#snip("../polaroid_work/src/check.rs", item("Check"), item("Found"))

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
its head as JSON, and what it carries beside it: a page of rows its rows as Arrow IPC, a
picture its bytes as they are.

- *Rows travel beside their answer as Arrow, and arrive as they were.* The head is JSON without
  them, so a frame is never written as text.
  #example("work/wire.rs", "rows_travel_beside_their_answer_as_arrow_and_arrive_as_they_were")
- *A column of categories crosses the wire, whatever chunks it lies in.* A frame that was
  collected lies in several chunks, Polars writes each chunk of categories with a dictionary of
  the ones it uses, and a file of Arrow takes one dictionary for a column. So a page is written
  as one chunk.
  #example("work/wire.rs", "a_column_of_categories_crosses_the_wire_whatever_chunks_it_lies_in")
- *The bytes of a picture travel beside their answer as they are.* JSON writes a byte as a
  number, about three and a half times its size, and writing and reading that would take longer
  than drawing the picture.
  #example("work/wire.rs", "the_bytes_of_a_picture_travel_beside_their_answer_as_they_are")
- *Messages follow one another, and a stream that ends between two ends them:* `receive` returns
  none, which is how a worker learns that the window is gone, and a window that a worker is.
  #example("work/wire.rs", "messages_follow_one_another_and_a_stream_that_ends_between_two_ends_them")
- *A message cut short, and rows where none belong, are refused with what is wrong.*
  #example("work/wire.rs", "a_message_cut_short_and_rows_where_none_belong_are_refused_with_what_is_wrong")
- *A number crosses the wire to its last bit.* A window knows the picture of the view it asked
  for by the numbers that come back with it, so a number that came back as its neighbour would
  be asked for again without end, and the figure would never stand still. `serde_json` reads a
  number
  exactly only with its feature `float_roundtrip`, which `polaroid_core` asks for and every
  crate of the program then has.
  #example("work/wire.rs", "a_number_crosses_the_wire_to_its_last_bit")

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
answer is all a menu and a form need, and it is the only time the schemas of blocks cross; the
holes of groups and of named expressions come with each check.

- *An opened worker knows each block's ports and schema, and the groups of the user's plugins.* The
  plugins beside the program are known the same way. A plugin that brings no kernel is still listed
  among the kernels, with why none of its name can
  be called.
  #example("work/open.rs", "an_opened_worker_knows_each_block_s_ports_and_schema_and_the_groups_of_the_user_s_plugins")
- *A plugin beside the file waits for a person, and loads once `allow` names it.* It is told
  with its library, which is a person's to allow or to forget; a plugin in the user's
  directory or beside the program loads by itself and is told with none.
  #example("work/open.rs", "a_plugin_beside_the_file_waits_for_a_person_and_loads_once_allow_names_it")
- *A plugin a person allowed and polaroid refuses is told with its library,* so that the word
  can be taken back.
  #example("work/open.rs", "a_plugin_a_person_allowed_and_polaroid_refuses_is_told_with_its_library")
- *A name in `allow` that is no plugin beside the file refuses the open,* with the command
  line's sentence, and the worker stands as it stood.
  #example("work/open.rs", "a_name_in_allow_that_is_no_plugin_beside_the_file_refuses_the_open")
- *A file never saved opens with the plugins of the user alone:* it has no directory to have
  plugins beside it. The plugins beside the program load too, as for every file.
  #example("work/open.rs", "a_file_never_saved_opens_with_the_plugins_of_the_user_alone")
- *A worker with no user directory opens with the program's blocks, and says why it has no
  plugin.*
  #example("work/open.rs", "a_worker_with_no_user_directory_opens_with_the_program_s_blocks_and_says_why_it_has_no_plugin")
- *A file opened again keeps the rows that were collected while its plugins are the same.* Each
  plugin says how long its library is and when it was written, so one that was built again is
  another. Rows are held by their revision and not by their file: whoever opens another file in the
  same worker collects it before it asks for rows, and asks for those of that collect alone.
  #example("work/open.rs", "a_file_opened_again_keeps_the_rows_that_were_collected_while_its_plugins_are_the_same")

== A check as data

#snip("../polaroid_work/src/check.rs", item("of", body: false), item("columns"))

`Check` is the core's pipeline (@core) without its plans: the same faults and the same `State`,
small however large the data is: it has the columns of every node and no row. A node's ports are not
in it: a window reads them from `Known` and the file, as it must before the first check has come.

- *A check tells how each node stands, what it reads, and which nodes write.*
  #example("work/check.rs", "a_check_tells_how_each_node_stands_what_it_reads_and_which_nodes_write")
- *A check tells the writers of a Run, or the fault that keeps it from writing,* as the core
  answers it (@core): a window asks no writer of a file that the command line refuses.
  #example("work/check.rs", "a_check_tells_the_writers_of_a_run_or_the_fault_that_keeps_it_from_writing")
- *A check gives the columns each node gives, or why they are not known.* So the answer to why a
  card is grey is always there, and no window has to ask for it. The columns an input reads are
  those of the frame the check names for it.
  #example("work/check.rs", "a_check_gives_the_columns_each_node_gives_or_why_they_are_not_known")
- *A check gives the holes of each group and of each named expression,* each as the schema of an
  object, which is what a form of a card of a group and of a call is walked from (@form).
  #example("work/check.rs", "a_check_gives_the_holes_of_each_group_and_of_each_named_expression")
- *A relative source starts at the directory of the file opened,* as it does for `polaroid run`.
  One of a file never saved is refused, since it has no directory (@core).
  #example("work/check.rs", "a_relative_source_starts_at_the_directory_of_the_file_opened")

== A collect

#snip("../polaroid_work/src/collector.rs", item("Collected"), item("collect"), item("written"))

A collect carries the file, and the worker checks it itself: a check is a few milliseconds beside
a collect, and so the worker that collects waits for no other. The frames are asked of the
session (@session), which keeps the rows of the frames the file keeps between collects, so an
edit below a kept frame costs what lies below it. What came is held until a collect
of another revision, for the pages and copies asked after it.

- *A collect answers frame by frame, with its rows counted or the fault that came instead.* The
  rows stay with the worker; the answer is a `Head` for each frame.
  #example("work/collect.rs", "a_collect_answers_frame_by_frame_with_its_rows_counted_or_the_fault_that_came_instead")
- *A frame comes without the columns its want leaves out.* A card of a plot asks its frame
  without the column of pictures, so showing its rows draws no picture.
  #example("work/collect.rs", "a_frame_comes_without_the_columns_its_want_leaves_out")
- *A collect says the bytes the kept frames hold,* which is the number on the Clear button.
  #example("work/collect.rs", "a_collect_says_the_bytes_the_kept_frames_hold")

#snip("../polaroid_work/src/facts.rs", item("holds"))

- *A fact tells a column's distinct values in order, or its least and its most.* It is a small
  query of its own, read from the kept rows where it can be, and nothing of it is kept; the frame
  it is of needs not be among the frames asked. At most 200 values are told, sorted and without
  null. A fact that cannot be told, of a column that is gone, is left out.
  #example("work/collect.rs", "a_fact_tells_a_column_s_distinct_values_in_order_or_its_least_and_its_most")

The writers named are run as `polaroid run` runs them (@run, @cli): into the directory the file
names, opened for the file, with the targets swapped in at the end and the log held as the lock
against another run. They read the kept rows of the collect before them.

- *The writers named write into the output directory of the file opened.*
  #example("work/collect.rs", "the_writers_named_write_into_the_output_directory_of_the_file_opened")
- *A file never saved collects its frames, and says why it writes nothing.*
  #example("work/collect.rs", "a_file_never_saved_collects_its_frames_and_says_why_it_writes_nothing")
- *A directory that holds other files is written into only once it is handed over:* the fault
  comes back as `written`, a window asks its person, and asks the Run again with
  `is_handed_over`.
  #example("work/collect.rs", "a_directory_that_holds_other_files_is_written_into_only_once_it_is_handed_over")
- *A collect that fails names the node that failed.* Polars does not say which node it was, so the
  worker runs each node above alone until one fails (@run), before it answers. A node found for one
  frame serves every frame below it, and a search that finds none is not made again. The search may
  take longer than the collect did, and ends with the worker where a person stops it.
  #example("work/collect.rs", "a_collect_that_fails_names_the_node_that_failed")

== Rows and copies

#snip("../polaroid_work/src/reader.rs", item("rows"), item("copy"))
#snip("../polaroid_work/src/cell.rs", item("Cell"))

- *Rows are a page of what was collected at the newest revision, and carry it,* so a page never
  lands under the head of another state of the file.
  #example("work/rows.rs", "rows_are_a_page_of_what_was_collected_at_the_newest_revision_and_carry_it")
- *Rows of a frame that no collect of the newest revision gave are refused.*
  #example("work/rows.rs", "rows_of_a_frame_that_no_collect_of_the_newest_revision_gave_are_refused")
- *The rows of a collect stay while the next is of the same revision,* so a table that a narrower
  collect was not asked for still turns its pages.
  #example("work/rows.rs", "the_rows_of_a_collect_stay_while_the_next_is_of_the_same_revision")
- *A copy is the cells as lines of tabs, headed by their names unless it is one cell.* A
  null is an empty cell.
  #example("work/rows.rs", "a_copy_is_the_cells_as_lines_of_tabs_headed_by_their_names_unless_it_is_one_cell")
- *A copy holds each value in full.* A number has all its digits, and a list all its items: a list
  and a struct are written as JSON, where a number that is none stays `NaN`. The bytes of a cell
  are written as Rust writes them, `b"\x00"`.
  #example("work/rows.rs", "a_copy_holds_each_value_in_full")
- *A cell with a tab, a line break or a quote at its start is quoted among others,* and a quote in
  it is doubled, as spreadsheets write such a cell and read it back. One cell alone is bare.
  #example("work/rows.rs", "a_cell_with_a_tab_a_line_break_or_a_quote_at_its_start_is_quoted_among_others")

== A picture

#snip("../polaroid_work/src/picture.rs", item("picture"))

A frame may have a column of pictures, one in each row, as a plot's has (@plot). A window asks
such a frame without that column, and then for the picture of the one row it shows: the worker
plans that frame once more by the pipeline of its newest collect, from the rows it keeps, takes
the one row, and collects the one column. Polars draws row by row, so no other row is drawn. It
knows no block by name: any frame with a column of bytes answers. The picture is made on the
worker's own thread, in turn with a collect.

A person who zooms asks for the picture again in another view, and the cursor needs to know
what lies under it. Both are asked of the block through two args, which the worker sets in
that node of the pipeline it last collected, for this one picture: `view`, the part of each axis to
draw, where 0 is the start of an axis of the whole figure and 1 its end; and `hover`, which
has the block add a column `hover` of JSON, the plot area of each panel and each point with
what it says, every place from 0 to 1 along the picture. So the worker and the window know no
scale and no mark, and a plugin's block that takes the two args zooms as `plot` does (@plot).
A window also says how much room it has for the picture, and the worker sets the `width` and
the `height` of the block to that: a figure is drawn for the place it is shown in, and none is
made smaller with its text. A block that does not take all it is asked refuses them, and its
picture is then drawn whole, as large as it is, and says nothing.
Only the block of that node is read again (@core), since checking the whole file again would
take as long as drawing the picture. A node inside a group is asked by its path and draws
as any other; a use of a group holds no block, so the picture of its output is drawn whole.

- *The picture of a row is drawn for that row alone,* though another row of the frame cannot
  be drawn, and carries the revision of the collect it is of.
  #example("work/picture.rs", "the_picture_of_a_row_is_drawn_for_that_row_alone_though_another_cannot_be_drawn")
- *A picture is drawn in the view asked, and says where its panels and points are.* The answer
  names the view it was asked in, so a window knows which picture it holds.
  #example("work/picture.rs", "a_picture_is_drawn_in_the_view_asked_and_says_where_its_panels_and_points_are")
- *A picture is drawn as large as asked, whatever size its args say.*
  #example("work/picture.rs", "a_picture_is_drawn_as_large_as_asked_whatever_size_its_args_say")
- *A row that cannot be drawn says why in place of its picture,* as does a row the frame does
  not have, a row with no picture, and a column that holds none.
  #example("work/picture.rs", "a_row_that_cannot_be_drawn_says_why_in_place_of_its_picture")

== Served over a pipe

#snip("../polaroid_work/src/serve.rs", item("serve"))

`serve` is the body of a worker's process. Two threads share the work: one reads the questions
and answers the pages and copies itself, from the rows held, and the other is
the worker. So a table scrolls while a Run is out. The worker stays on the thread that called
`serve`: where it panics the process ends, its pipes end with it, and whoever reads them knows.

- *A page of rows is answered while another question is out.*
  #example("work/child.rs", "a_page_of_rows_is_answered_while_another_question_is_out")
- *Serving ends when the questions end, and with what is wrong of one that is not read.* What
  was asked before the end is still answered.
  #example("work/child.rs", "serving_ends_when_the_questions_end_and_with_what_is_wrong_of_one_that_is_not_read")

== A child process

#snip(
  "../polaroid_work/src/child.rs",
  item("Child"),
  item("Answers"),
  item("start", body: false),
  item("ask", body: false),
  item("as_child"),
)

A window keeps a worker in a child process, so that a collect can be ended whatever Polars is
doing: by ending the process. The child is the program's own executable, started again with
`POLAROID_CHILD` set, so a person's own program with more blocks has them in its workers too, and
no command of the command line is a worker's. A program makes itself one with a single
call at its start, `as_child`, as `polaroid` does (@cli) and the example program of the tests:

#snip("work/worker.rs", item("main"))

A question is written on a thread of the child's own, so a large file never holds the thread that
asks. The answers are the other half, to be read wherever a window waits for them. Nothing is
said when a child ends: its answers end, for whatever reason it did.

- *A child answers what a worker on a thread answers, and rows cross its pipe.*
  #example("work/child.rs", "a_child_answers_what_a_worker_on_a_thread_answers_and_rows_cross_its_pipe")
- *Dropping a child ends its process, whatever it is doing, and its answers end.* This is Stop
  and Clear, and the end of a check that an edit overtakes: there is no question that stops.
  #example("work/child.rs", "dropping_a_child_ends_its_process_whatever_it_is_doing_and_its_answers_end")
- *A child that dies ends its answers, and another is started in its place.* A question to one
  that has ended is not asked, and the end of the answers is what says so.
  #example("work/child.rs", "a_child_that_dies_ends_its_answers_and_another_is_started_in_its_place")

Measured on 2026-12-31 with the test `a_check_through_a_child_is_measured`, in the debug profile:
a check of 300 nodes takes 1.8 ms on a thread and 2.9 ms asked of a child and read back, and a
child is started and has answered its first check in 11 ms. So the checker is a child too, and
the two workers a window starts are the same `Worker`.
