// The chapter of the window: what it holds of a pipeline file, and what it shows of it.
#import "figures.typ": *

= The window <gui>

The crate `polaroid_gui` is the editor's window. It is built in the order of the plan, and so far it is a viewer: it shows the nodes of a file as tiles, wired
and ringed as a check found them, on a board that is panned and zoomed. Nothing is edited yet.

#snip("../polaroid_gui/src/lib.rs", part("pub use"))

== Keys

#snip("../polaroid_gui/src/keys.rs", item("Key"), item("Keys"), item("new", body: false), item("of", body: false))

A card is known by a key, a number given to its node when the file is opened. All that the
window keeps of a card, and the board that draws it, go by the key, so a node renamed is the same
card still, and two nodes of one id, which the core refuses, are two cards that a person can
tell apart and mend. A worker never sees a key: it is told of nodes by their ids.

- *Every node has a key of its own, in the file and in each group.*
  #example("gui/keys.rs", "every_node_has_a_key_of_its_own_in_the_file_and_in_each_group")

== What is shown

#snip("../polaroid_gui/src/shown.rs", item("Shown"), item("Card"), item("Status"))

`Shown` is what the canvas draws, and it is a result: `Shown::new` makes it again from the file
and from what the workers told, after each edit and each answer, so a view reads no file and
asks no question. It grows with the nodes of the list shown and not with their data. So far it
is of the file's own nodes, each a tile.

#snip("../polaroid_gui/src/shown.rs", item("new", body: false))

- *A card is a tile where its node says, and stands where its node stands.* The place is the
  `x` and `y` of the node's `ui`; a `Spot` says where the node stands in its list, which is how
  an edit names it (@edit).
  #example("gui/shown.rs", "a_card_is_a_tile_where_its_node_says_and_stands_where_its_node_stands")
- *A node with no place lies a column right of what it reads, under the last there.* A file
  written by hand is drawn so, a source in the first column. The place is not written into the
  file, so opening such a file changes nothing of it.
  #snip("../polaroid_gui/src/shown/places.rs", item("places"), item("columns"))
  #example("gui/shown.rs", "a_node_with_no_place_lies_a_column_right_of_what_it_reads_under_the_last_there")
- *Nodes that read each other in a ring are placed all the same.*
  #example("gui/shown.rs", "nodes_that_read_each_other_in_a_ring_are_placed_all_the_same")
- *A card has the ports of its block, and a card of a group those of the group:* an input for
  each `input` node of the group and an output for each `output` node, by its id. The ports of
  a block are what the worker told when the file was opened (@work).
  #snip("../polaroid_gui/src/shown/ports.rs", item("ports", body: false))
  #example("gui/shown.rs", "a_card_has_the_ports_of_its_block_and_a_card_of_a_group_those_of_the_group")
- *A card of what is not known has the inputs wired and the outputs read of it,* so a file with
  a block of a plugin that did not load is drawn with its wires.
  #example("gui/shown.rs", "a_card_of_what_is_not_known_has_the_inputs_wired_and_the_outputs_read_of_it")
- *A wire runs from the output read to the input that reads it.* An input that reads a node
  that is not there, or an output its node has not, has no wire; the check says so of the node.
  #snip("../polaroid_gui/src/shown/wires.rs", item("wires", body: false))
  #example("gui/shown.rs", "a_wire_runs_from_the_output_read_to_the_input_that_reads_it")
- *A card is checked or faulty as its node was found, and one that waits is neither.* A node
  that waits for a wire is not wrong, and its card says what it waits for.
  #snip("../polaroid_gui/src/shown.rs", item("stands"))
  #example("gui/shown.rs", "a_card_is_checked_or_faulty_as_its_node_was_found_and_one_that_waits_is_neither")
- *A file refused as a whole still shows a card for each node, and its fault at the foot.*
  #example("gui/shown.rs", "a_file_refused_as_a_whole_still_shows_a_card_for_each_node_and_its_fault_at_the_foot")
- *Before a worker told anything, the cards are drawn with the ports the file wires.*
  #example("gui/shown.rs", "before_a_worker_told_anything_the_cards_are_drawn_with_the_ports_the_file_wires")

== The editor

#snip("../polaroid_gui/src/editor.rs", item("Editor"), item("Told"), item("Message"))

All that the window holds is in `Editor`. The file is one `Document` behind a pointer, so a
question holds it and copies nothing. `told` is what the workers answered, and `shown` follows
from the two. The editor starts no process and reads no file: `open` returns what it asks, and
`update` takes an answer in, so every rule of it is tested with a worker on the test's own
thread, or with none.

#snip("../polaroid_gui/src/editor.rs", item("open", body: false), item("update"))

- *An editor first asks what surrounds the file, and then for a check of it.* Both are asked at
  once, and a worker answers them in turn.
  #example("gui/editor.rs", "an_editor_first_asks_what_surrounds_the_file_and_then_for_a_check_of_it")
- *Before a check came, and after one of another revision, no card is ringed.* A check brings
  back the revision of the file it is of, and the editor keeps one only of the file as it
  stands.
  #example("gui/editor.rs", "before_a_check_came_and_after_one_of_another_revision_no_card_is_ringed")
- *The fault of a file refused as a whole is said at the foot of the window.*
  #example("gui/editor.rs", "the_fault_of_a_file_refused_as_a_whole_is_said_at_the_foot_of_the_window")

== A tile

#snip("../polaroid_gui/src/card/tile.rs", item("tile"))
#snip("../polaroid_gui/src/canvas.rs", item("view"))

A closed card is a tile: a plate, under it the name of its block and its id. Beside the plate
is room for a column of three controls, which come with the cards that open. The plate is
empty until icons are drawn. The canvas hands the board a card for each tile, with its ports
spread evenly down its edges and a ring in the colour of how its node stands; what the look of
the window knows of a pipeline, such as that colour, is in the window's own `theme`.

#snip("../polaroid_gui/src/theme.rs", item("ring"))

- *A tile says the block and the id of its node.* A long id is cut in its middle, since an id is
  told from the next by how it ends as much as by how it starts.
  #example("gui/editor.rs", "a_tile_says_the_block_and_the_id_of_its_node")
- *A card is ringed pale green where its node is checked, and pale red where it is faulty.* A
  node that waits for a wire has no ring. The full colours are for a node that ran or failed.
  #example("gui/editor.rs", "a_card_is_ringed_pale_green_where_its_node_is_checked_and_pale_red_where_it_is_faulty")
- *What is wrong with a node is said while the cursor rests on its tile.*
  #example("gui/editor.rs", "what_is_wrong_with_a_node_is_said_while_the_cursor_rests_on_its_tile")

== The program

#snip("../polaroid_gui/src/run.rs", item("Window"), item("run"), item("told"))

`run` is the program around the editor, and all of the window that is not tested by a
simulator: it starts the worker, hands it what the editor asks, hands the editor what it
answers, and opens the window with every card in view, since the cards of a file may lie
anywhere. The worker is this very program started again (@work), kept beside the editor so
that it ends with the window. Its answers are read on a thread of their own and come to the
window as messages. The title of the window is the name of the file, and nothing of the
program. The command line starts it as `polaroid gui <file>` (@cli).

- *A worker that is lost is said at the foot of the window, and the cards stay.* A worker is
  lost where it cannot be started, where an answer of it does not read, and where its answers
  end; each is told as the reason in place of an answer.
  #example("gui/editor.rs", "a_worker_that_is_lost_is_said_at_the_foot_of_the_window_and_the_cards_stay")
