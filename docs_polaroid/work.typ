// The chapter of the worker: what a window asks of a pipeline, and how the answers travel.
#import "figures.typ": *

= The worker <work>

A window works nothing out of data. It asks, and a worker answers: what a file's plugins bring,
what a check finds, the rows of a frame, a picture. The crate `polaroid_work` is those questions
and answers as plain data, the bytes they travel as, and the worker itself. This chapter grows
with the crate; so far it has the questions, the answers and the wire.

#snip("../polaroid_work/src/lib.rs", part("pub use"))

== Questions and answers

#snip("../polaroid_work/src/ask.rs", item("Ask"), item("Want"), item("Fact"))
#snip("../polaroid_work/src/answer.rs", item("Answer"), item("Head"), item("Rows"))
#snip("../polaroid_work/src/check.rs", item("Check"), item("Found"), item("Detail"))

A question holds the file by pointer, so making one copies nothing. A check and a collect name
the `revision` of the file they are of, and the answer brings it back, so an answer that comes
late is known for what it is. `Check` is the core's pipeline without its plans: the same faults
and the same `State`, small however large the file is, since the columns and resolved args are
sent only of the nodes a window shows. Rows stay with the worker: a table asks for the page it
shows, so a frame of ten million rows costs a window what one page costs.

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
