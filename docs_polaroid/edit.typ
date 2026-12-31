// The chapter of edits: every change of a pipeline file as a value, made whole or not at all.
#import "figures.typ": *

= Edits <edit>

The crate `polaroid_edit` is how the editor changes a pipeline file. Every change is an *edit*, a
value of one enum, and one function makes it on a copy of the document: the file after it, or a
sentence that says why it cannot be made. It uses the core's `Document` and nothing of a window,
and it does no Polars work, so each of its rules is a test of values. The window
(@gui) makes every change of a file through it.

#snip("../polaroid_edit/src/lib.rs", part("pub use"))

== A place

#snip("../polaroid_edit/src/place.rs", item("List"), item("Spot"), item("Place"), item("Root"), item("end"))

A *place* is one address for everything in the file a person can point at: what it is in, a node
or the file, and a JSON pointer into that as the file writes it. `/args/n`, `/with/column`,
`/inputs/1`, `/enabled` and `/ui/x` are places in a node; `/expressions/clean`,
`/values/limits/most`, `/groups/trim/defaults/n`, `/directory` and `/ui/tags/clean` are places in
the file. So a place reads the same in a test, in a fault of the core's and in the file itself.

*A node is named by where it stands,* its list and its number in that list, and not by its id. A
file with two nodes of one id, which the core refuses as a whole, still has two nodes to point
at, and either can be changed to mend it. A list is the file's own, a group's, or a group a
plugin brings; the last is read and never changed.

== An edit, and what `apply` promises

#snip("../polaroid_edit/src/edit.rs", item("Edit"), item("Applied"), item("Came"), item("Around"))

#snip("../polaroid_edit/src/apply.rs", item("apply", body: false))

+ *All or nothing.* `apply` works on a copy, so after a refusal the caller has the file as it
  was. An `All` makes each of its edits on what the one before left, and none of them if one is
  refused.
  #example("edit/put.rs", "an_all_makes_each_edit_on_what_the_one_before_left_or_none_of_them")
+ *An edit after which the core would refuse the file as a whole is refused, in the core's
  words:* "two things are called `clean`". The rules are the core's own (@core, "The file as a
  whole"), asked of the document after the edit; `Around` tells them the names of blocks,
  each with its outputs, which the window has from its checker and which are none until it
  answered.
  #example("edit/put.rs", "an_edit_after_which_the_core_would_refuse_the_file_is_refused_in_the_cores_words")
+ *A file the core already refuses takes every edit,* so that a person can mend it.
  #example("edit/put.rs", "a_file_the_core_already_refuses_takes_every_edit_so_that_it_can_be_mended")
+ *Nothing else is refused that the core can judge.* A wrong value, a wire to a frame that is not
  there: the edit is made, and the core's fault shows where it belongs.

`Came` says, for each list an edit changed, where each node now in it stood before, so that
whatever a window holds for a card stays with the card. An edit that moves no node says nothing,
and then every node stands where it stood.
#example("edit/put.rs", "a_put_that_moves_no_node_says_that_every_node_stands_where_it_stood")

#snip("../polaroid_edit/src/changed.rs", item("Changed"), item("of"))

*An edit says what it changed: nothing, a look, `ui` alone, or what the core reads.* A look is how a
card or an entry lies open, `open` in `ui`, and nothing else. What changed is read off the file
before and the file after, as they are written, and never off the shape of the edit. The core
carries `ui`, of a node or of the file, and never reads it (@core), so no check reads it and an edit
of `ui` alone asks for none. An edit of nothing, as a value put where it stands, is none to its
caller.
#example("edit/put.rs", "an_edit_says_what_it_changed_nothing_a_look_ui_alone_or_what_the_core_reads")

*The place of an edit is the place of its `Put`, or of the first in an `All`;* undo joins the
steps of one scrub by it.
#example("edit/put.rs", "the_place_of_an_edit_is_the_place_of_its_put_or_of_the_first_in_an_all")

== Put

`Put` puts a value at a place, and takes out what is there when it is given none. The first key
of the pointer names a field, and the rest leads into that field as JSON.

- *A value is written at its pointer as the file writes it.*
  #example("edit/put.rs", "a_put_writes_a_value_at_a_pointer_into_a_node_as_the_file_writes_it")
- *Nothing put takes out what is there, and an item taken out of a list moves the later ones
  up.* What is not there is taken out of nothing: the edit is made and the file is as it was.
  #example("edit/put.rs", "a_put_of_nothing_takes_out_what_is_there_and_the_later_items_of_a_list_move_up")
- *A put makes each object its pointer lacks,* so the first `/ui/x` of a node makes its `ui`.
  #example("edit/put.rs", "a_put_makes_each_object_its_pointer_lacks")
- *A put at the length of a list adds an item, and one past it is refused:* "nothing is put at
  `/args/by/3`: a list of 1 has no item `3`". A number or a text holds nothing: "`1` is neither
  an object nor a list, so it has no `deep`".
  #example("edit/put.rs", "a_put_at_the_length_of_a_list_adds_an_item_and_past_it_is_refused")
- *A put at an input of a kernel's call makes those before it that the call lacks null,* so each
  has its number: put at `/inputs/1` of a call with none, `inputs` is `[null, …]`. A call that the
  file writes with no `inputs` gets the list.
  #example("edit/put.rs", "a_put_at_an_input_of_a_kernels_call_makes_those_before_it_that_the_call_lacks_null")

In a node a put reaches `args`, `with`, `inputs`, `enabled` and `ui`:

- *Args taken out whole are empty args, and a node whose `enabled` is taken out is on,* as a
  node is that the file gives neither.
  #example("edit/put.rs", "args_taken_out_whole_are_empty_and_a_node_whose_enabled_is_taken_out_is_on")
- *An input is wired by a put at its number,* `/inputs/1`, of a frame as the file writes it or
  of null, and the inputs before it that the node lacks are not wired. The inputs end in no
  null, so a node that reads nothing writes none. A text that is no frame is refused in the
  core's words: "a frame is written `node/output`, not `b`".
  #example("edit/put.rs", "an_input_is_wired_by_a_put_at_its_number_and_the_inputs_end_in_no_null")
- *A put into `with` gives a hole its value, and nothing put takes the entry out.*
  #example("edit/put.rs", "a_put_into_with_gives_a_hole_its_value_and_nothing_takes_the_entry_out")
- *The id and the block of a node are no places of a put,* and neither is a pointer that names
  no field: "nothing is put at `/id`: no edit puts at `id` of a node". An id has an edit of its
  own, which takes the wires along.
  #example("edit/put.rs", "a_put_reaches_neither_the_id_nor_the_block_of_a_node_nor_a_place_that_names_no_field")
- *A node that does not stand there, or stands in a plugin's group, is not changed:* "the file
  has no node 4", "the group `kit.trim` of a plugin is not the file's to change".
  #example("edit/put.rs", "a_put_at_a_node_that_does_not_stand_there_or_stands_in_a_plugins_group_is_refused")

In the file a put reaches `expressions`, `values`, `groups`, `directory`, `polars` and `ui`:

- *An expression, a value, a default of a group and the directory are put as the file writes
  them.* A new entry stands last in its list. What is read back must be what the file can hold,
  so a directory that is no text is refused as serde says it.
  #example("edit/put.rs", "an_expression_a_value_a_default_of_a_group_and_the_directory_are_put_as_the_file_writes_them")
- *The version of Polars is put as text and never taken out,* as every file says which it is for.
  #example("edit/put.rs", "the_version_of_polars_is_put_as_text_and_never_taken_out")
- *Nothing put at a name removes the entry.* A group is put whole or by one of its defaults; its
  nodes are places of their own, in the list of the group. A group put whole, or removed, is a
  list made anew, and `Came` says so.
  #example("edit/put.rs", "nothing_put_at_a_name_removes_the_entry_and_a_group_put_whole_is_a_list_made_anew")

== Nodes added, removed, renamed and kept

A node is added, removed and renamed by an edit of its own, since each takes along what follows
from it: the wires of its list, the kept frames of the file, and the ports of every card of a
group. A put changes one place; these change the node and its readers together.

- *Nodes are added at the end of their list,* and `Came` says which are new. The caller gives
  each its id; an id the list already has is refused in the core's words, "two nodes have the id
  `a`", and in a group the sentence starts with the group.
  #example("edit/nodes.rs", "nodes_are_added_at_the_end_of_their_list_and_came_says_which_are_new", "a_node_added_under_an_id_of_its_list_is_refused_in_the_cores_words")
- *Nodes added to a group the file lacks make the group.*
  #example("edit/nodes.rs", "nodes_added_to_a_group_the_file_lacks_make_the_group")
- *A card added where its group would hold itself is refused:* "the group `trim` would hold
  itself, in `again`", whether the card is of that group or of one that leads to it. The core
  would fault the circle at every card of it; this one refusal is kept because a person never
  means it.
  #example("edit/nodes.rs", "a_card_added_where_its_group_would_hold_itself_is_refused")
- *A node added by its block takes an id that is free, and lies where it is put.* `added`
  makes the edit a menu makes of a block or of a group: the node is `limit_1` for a `limit`,
  unwired, with no args, since what the schema of its block defaults is shown and not written.
  #example("edit/nodes.rs", "a_node_added_by_its_block_takes_an_id_that_is_free_and_lies_where_it_is_put")
- *A group put in as a copy leaves its nodes, and no card of it.* `copied_in` adds a card and
  ungroups it as one edit, so the nodes follow no later edit of the group, and are wired to each
  other alone.
  #example("edit/nodes.rs", "a_group_put_in_as_a_copy_leaves_its_nodes_and_no_card_of_it")
- *A removed node takes along the wires and the kept frames that read it.* The inputs that read
  it are not wired any more, unless it was a step of one input, and a frame of it leaves `keep`.
  Nodes are removed by where they stand, several at once, and `Came` says where each node that stays
  stood.
  #example("edit/nodes.rs", "a_removed_node_takes_along_the_wires_and_the_kept_frames_that_read_it", "nodes_are_removed_by_where_they_stand_and_a_place_with_no_node_is_refused")
- *A removed step of one input hands on what it read,* as one that is not enabled does (@core): what
  read its `frame` reads that. A node with its first input alone wired is taken for such a step. One
  that reads several frames, or none, has nothing to hand on, and one of several outputs is read by
  other names, so its readers are not wired any more.
  #example("edit/nodes.rs", "a_removed_step_of_one_input_hands_on_what_it_read")
- *A renamed node is read under its new id by every wire and kept frame of its list.* A node of
  the same id in another list is another node. An id the core refuses is refused in its words.
  #example("edit/nodes.rs", "a_renamed_node_is_read_under_its_new_id_by_every_wire_and_kept_frame_of_its_list", "a_node_renamed_to_an_id_the_core_refuses_is_refused_in_the_cores_words")
- *A node cannot be given the id of another node of its list:* "the id `b` is taken". A node of
  another list may have it.
  #example("edit/nodes.rs", "a_node_cannot_be_given_the_id_of_another_node_of_its_list")
- *Of two nodes with one id, the one that stays keeps the wires and the kept frames.* Such a
  file is refused by the core, and this is how a person mends it: removing or renaming either
  node leaves the readers with the other.
  #example("edit/nodes.rs", "of_two_nodes_with_one_id_the_one_that_stays_keeps_the_wires_and_the_kept_frames")

The `input` and `output` nodes of a group are the ports of each of its cards (@core): a card's
input is the `input` node of that number, and its output is named by the id of an `output` node.

- *A removed `output` node unwires its output of every card of the group,* in the file and in
  each group, and a kept frame of it leaves `keep`.
  #example("edit/nodes.rs", "a_removed_output_node_unwires_its_output_of_every_card_of_the_group")
- *A removed `input` node takes that input out of every card of the group,* and the later inputs
  of the card move up with the later `input` nodes.
  #example("edit/nodes.rs", "a_removed_input_node_takes_that_input_out_of_every_card_of_the_group")
- *A renamed `output` node renames its output of every card, and a renamed `input` node changes
  no card.*
  #example("edit/nodes.rs", "a_renamed_output_node_renames_its_output_of_every_card_and_an_input_node_none")
- *A frame is kept once, and let go.* A frame that names no node of the file is refused in the
  core's words: "'z/frame' in `keep` names no node of the file".
  #example("edit/nodes.rs", "a_frame_is_kept_once_and_let_go_and_one_that_names_no_node_is_refused")
- *An `All` says where each node stood before the first of its edits,* so the caller follows
  one answer whatever the edit was.
  #example("edit/nodes.rs", "an_all_says_where_each_node_stood_before_the_first_of_its_edits")

== Names renamed and moved

An expression, a value and a group share one set of names (@core). A name is given by a put at
its place; these two edits change a name that is there.

- *A renamed value or expression is named anew by every reference to it,* in the args, the
  `enabled` and the `with` of every node, in every named thing and in every default of a group,
  and it stands where it stood in its list. What a reference is, is the core's to say: an
  object the core reads as no reference keeps its text.
  #example("edit/names.rs", "a_renamed_value_or_expression_is_named_anew_by_every_reference_and_stands_where_it_stood")
- *A renamed group renames every card of it,* and `Came` says that the nodes of the list under
  the new name stood in the list under the old one, and gives the two names.
  #example("edit/names.rs", "a_renamed_group_renames_every_card_of_it_and_came_says_where_its_nodes_stood")
- *The users of a name are the users of its new name after a rename, and nothing names the old one.*
  A rename writes the new name at every place that `users` lists.
  #example("edit/names.rs", "the_users_of_a_name_are_the_users_of_its_new_name_after_a_rename_and_nothing_names_the_old_one")
- *What `ui` keeps under a name moves with it:* its tags, where its chip lies on the canvas of
  the file and of each group, whether its entry lies open, and what `ui` keeps of a group. A
  renamed entry has a name of a person's from then on, so it leaves `ui.unnamed`.
  #example("edit/names.rs", "what_ui_keeps_under_a_name_moves_with_it_and_the_name_is_a_persons_from_then_on")
- *A name the core refuses is refused in its words,* "two things are called `clean`", "a name
  is empty", and a name the file lacks is none to rename: "the file has nothing called `nope`".
  A thing renamed to its own name is as it was.
  #example("edit/names.rs", "a_name_the_core_refuses_is_refused_in_its_words_and_a_name_the_file_lacks_is_none")
- *A value with the name of a block is no group, so no node of that block follows it.* Only a
  group is the block of a card; an expression or a value may share its name with a block.
  #example("edit/names.rs", "a_value_with_the_name_of_a_block_is_no_group_so_no_node_of_that_block_follows_it")
- *In a file with a value and a group of one name a rename is the value's, and the cards stay with
  the group.* The core refuses such a file, and a person mends it by renaming one of the two. An
  expression is as a value here.
  #example("edit/names.rs", "in_a_file_with_a_value_and_a_group_of_one_name_a_rename_is_the_values_and_the_cards_stay_with_the_group")
- *An entry is moved to a place of its list, the last at most.* The order of a list of the file
  is the order of its sidebar, so no order is kept twice.
  #example("edit/names.rs", "an_entry_is_moved_to_a_place_of_its_list_the_last_at_most")

== A group made, and a card ungrouped

`Group` moves nodes of a list into a new group and leaves one card of it. `Ungroup` is its
reverse for one card: the group stays in the file, used or not.

- *A group takes the nodes, and a card of it stands where the first of them stood,* at the top
  left of what it took. The card is `part_1` for a group `part`. `Came` says which nodes of the
  group stood where in the list. What a node gave itself in its `with` stays its own.
  #example("edit/group.rs", "a_group_takes_the_nodes_and_a_card_of_it_stands_where_the_first_of_them_stood")
- *A frame read from outside is an input of the group, and one read outside, kept or read by
  nothing is an output.* Each such frame is one port, `in_1`, `out_1`, however many nodes read
  it; the card is wired to what the inputs stand for, and what read a node now reads the card.
  Until the checker answered, the outputs of a block are not known, and one that nothing reads
  gets no end.
  #example("edit/group.rs", "a_frame_read_from_outside_is_an_input_of_the_group_and_one_read_outside_kept_or_read_by_nothing_is_an_output")
- *A hole the nodes of a group leave open is given by its card from above,* as `{"$arg": "n"}`,
  so nodes grouped inside a group read its holes as before. The ports of a group are not
  grouped.
  #example("edit/group.rs", "a_hole_the_nodes_of_a_group_leave_open_is_given_by_its_card_from_above")
- *A group of no node, of a node the list lacks, or under a name that is taken is refused.*
  #example("edit/group.rs", "a_group_of_no_node_of_a_node_the_list_lacks_or_under_a_name_that_is_taken_is_refused")
- *A card ungrouped right after its group was made leaves the nodes as they were:* their ids,
  wires, kept frames and places.
  #example("edit/group.rs", "a_card_ungrouped_right_after_its_group_was_made_leaves_the_nodes_as_they_were")
- *A hole of an ungrouped node is filled with what the card gave, or the group's default,* by
  the core's `fill` (@core), so the node means alone what it meant under the card. A hole the
  node gives itself stays. Where the file cannot write what a hole was given, the card is not
  ungrouped, and the reason says why.
  #example("edit/group.rs", "a_hole_of_an_ungrouped_node_is_filled_with_what_the_card_gave_or_the_groups_default")
- *An ungrouped node takes a fresh id where its own is taken, and lies where the card lay,*
  the nodes as far from each other as in the group. The fresh id is its own with a number, `x_2`.
  #example("edit/group.rs", "an_ungrouped_node_takes_a_fresh_id_where_its_own_is_taken_and_lies_where_the_card_lay")
- *A place worked out for a card or a node is written as a whole number,* as the window writes
  the place of a card that is let go: the top left of what a group took, and where an ungrouped
  or a pasted node lies. A place that holds a fraction is rounded where its node is moved, so the
  distance of two nodes can change by one at the most.
  #example("edit/group.rs", "a_place_worked_out_for_a_card_or_a_node_is_written_as_a_whole_number")
- *What read an ungrouped card reads what its output read, and an unwired end unwires.* A kept
  frame follows, or is let go where nothing is left to keep.
  #example("edit/group.rs", "what_read_an_ungrouped_card_reads_what_its_output_read_and_an_unwired_end_unwires")
- *What read an output inside the group reads what that read, and a wire to no node is let go:* a
  node of the list that has the id may be another one. An output that reads an output is followed
  too.
  #example("edit/group.rs", "what_read_an_output_inside_the_group_reads_what_that_read_and_a_wire_to_no_node_is_let_go")
- *A card of a plugin's group is ungrouped too,* which is how a person takes a copy of such a
  group to change, its holes filled. A card of no group is refused.
  #example("edit/group.rs", "a_card_of_a_plugins_group_is_ungrouped_too_and_a_card_of_no_group_is_refused")

== What an edit takes along

After an edit is made, `apply` compares the file before it and after it, and drops what the edit
left with nothing to belong to. It is the third promise: *an edit takes along what follows from
it, and nothing else.* What was stray before the edit, in a file a person wrote by hand, is left
alone and shown as the fault it is.

- *A `with` entry goes with the hole an edit takes out of the args,* since the core faults an
  entry that no hole reads. An entry that gave no hole before the edit stays.
  #example("edit/tidy.rs", "a_with_entry_goes_with_the_hole_an_edit_takes_out_of_the_args_and_a_stray_one_stays")
- *A hole that leaves a group leaves the `with` of every card of it and its default,* in the file
  and in each group, since the core faults a default that no hole reads. A group that handed the
  hole on to it loses the hole likewise, and so on outward. Where a value has the name of the
  group too, which the core refuses, what the cards give stays.
  #example("edit/tidy.rs", "a_hole_that_leaves_a_group_leaves_the_with_of_every_card_of_it_and_its_default")
- *A hole that leaves a function leaves the `with` of every call of it.* A call in a node, an
  expression or a value that gives nothing more has no `with`.
  #example("edit/tidy.rs", "a_hole_that_leaves_a_function_leaves_the_with_of_every_call_of_it")
- *What `ui` keeps under a name goes with the name:* its tags, where its chip lies and
  whether its entry lies open.
  #example("edit/tidy.rs", "what_ui_keeps_under_a_name_goes_with_the_name")
- *An entry with no name of a person's goes once nothing names or places it,* and then each
  such entry that it alone named. It is one of `ui.unnamed`, made where content was pulled or
  pushed out of a slot; it is placed while a chip of it lies on a canvas or anything names it.
  An entry with a name of a person's stays, used or not.
  #example("edit/tidy.rs", "an_entry_with_no_name_of_a_persons_goes_once_nothing_names_or_places_it_then_what_it_named")
- *The list of entries without a name goes with the last of them,* so that a part carried out to the
  canvas and back leaves the file as it was.
  #example("edit/lay.rs", "the_list_of_entries_without_a_name_goes_with_the_last_of_them")

== What a window asks of the file

#snip(
  "../polaroid_edit/src/questions.rs",
  item("users", body: false),
  item("holes", body: false),
)
#snip(
  "../polaroid_edit/src/free.rs",
  item("free_id", body: false),
  item("free_name", body: false),
)

- *The users of a name are the places of its references and the cards of a group,* nodes first,
  list by list, then the named things and the defaults. A card names its group at `/block`.
  #example("edit/questions.rs", "the_users_of_a_name_are_the_places_of_its_references_and_the_cards_of_a_group")
- *The holes of a node are named in the order they first stand in its args and `enabled`,* each
  once, those a call is given among them.
  #example("edit/questions.rs", "the_holes_of_a_node_are_named_in_the_order_they_first_stand_in_its_args_and_enabled")
- *The holes of a card of a group are those of its group,* of the file or of a plugin, after those
  its own `enabled` reads.
  #example("edit/questions.rs", "the_holes_of_a_card_of_a_group_are_those_of_its_group")
- *A free id is the stem with the first number no node of the list has:* `limit_1`, `limit_2`.
  #example("edit/questions.rs", "a_free_id_is_the_stem_with_the_first_number_no_node_of_the_list_has")
- *A free name is the stem, or the stem numbered from two, that nothing has:* no expression,
  value or group of the file, no block and no group of a plugin.
  #example("edit/questions.rs", "a_free_name_is_the_stem_or_the_stem_numbered_from_two_that_nothing_has")

== A drop <edit-drop>

#snip(
  "../polaroid_edit/src/drop.rs",
  item("Carried"),
  item("Onto"),
  item("Slot"),
  item("dropped"),
  item("lifted"),
)

A person carries an entry by its name, or what a slot holds, and lets it go on a slot, on the
canvas, on the sidebar or on the line of an entry there. `dropped` is the whole rule of that: it
reads the file and returns the one edit the drop makes, or none where the drop goes back and
nothing changes. It changes nothing itself, so a window asks it for every slot in view to know
which of them take what is carried, and makes the edit of the one the cursor is on.

#snip("../polaroid_edit/src/drop/holds.rs", item("Holds"), item("of"))

A drop asks each side once what it holds, the slot that is carried from and the slot that is
let go on: nothing, a name, what was typed, or what holds a hole. In the rules below a name and
what was typed hold no hole. What holds one has a rule of its own, since a hole that leaves its
node or its function leaves every `with` that gave it (see "What an edit takes along" above).

#snip("../polaroid_edit/src/drop/slot.rs", item("slotted"), item("moved"), item("lies_in"), item("copied"))

- *A name let go on an empty slot is put there as a reference, and nothing comes out.*
  #example("edit/drop.rs", "a_name_let_go_on_an_empty_slot_is_put_there_as_a_reference_and_nothing_comes_out")
- *A name let go on a name takes its place.*
  #example("edit/drop.rs", "a_name_let_go_on_a_name_takes_its_place")
- *What was typed in a slot comes out beside its card as a chip without a name,* so a drop
  loses nothing. The window says where beside the card there is room.
  #example("edit/drop.rs", "what_was_typed_in_a_slot_comes_out_beside_its_card_as_a_chip_without_a_name")
- *A drop on what was typed goes back where there is no room beside it,* as in an entry of
  the sidebar that lies on no canvas.
  #example("edit/drop.rs", "a_drop_on_what_was_typed_goes_back_where_there_is_no_room_beside_it")
- *A slot that holds a hole takes nothing,* as a hole pushed out would be a hole of nothing.
  #example("edit/drop.rs", "a_slot_that_holds_a_hole_takes_nothing")
- *The default of a group takes nothing,* as a default is plain JSON, which names nothing.
  #example("edit/drop.rs", "the_default_of_a_group_takes_nothing")
- *An expression is no value, and a value stands under a literal where an expression is
  taken,* as the core reads it there (@core).
  #example("edit/drop.rs", "an_expression_is_no_value_and_a_value_stands_under_a_literal_where_an_expression_is_taken")
- *A value under a literal is the name it is to every drop:* carried to where a value is
  taken it stands bare, a name let go on it takes its place, and let go on the canvas it is
  the chip of its value.
  #example("edit/drop.rs", "a_value_under_a_literal_is_the_name_it_is_to_every_drop")
- *A call of a kernel is what was typed, to every drop:* it names no entry of the file, so let
  go on the canvas it is a chip without a name its slot names, its hole on the rail is named
  after the field, and a name let go on it pushes it out beside its card, or goes back where
  there is no room.
  #example("edit/drop.rs", "a_call_of_a_kernel_is_what_was_typed_to_every_drop")
- *An entry does not name itself.*
  #example("edit/drop.rs", "an_entry_does_not_name_itself")
- *A whole entry takes a drop while it holds nothing.* What it holds is changed in its own form,
  and is not pushed out by a drop.
  #example("edit/drop.rs", "a_whole_entry_takes_a_drop_while_it_holds_nothing")
- *A name let go on the line of another takes its place in the file.* Both are expressions, or
  values, or groups; else it goes back, and so does a name let go on its own line.
  #example("edit/drop.rs", "a_name_let_go_on_the_line_of_another_takes_its_place_in_the_file")
- *A name lifted out of a slot leaves it, and stands where it is let go.*
  #example("edit/lift.rs", "a_name_lifted_out_of_a_slot_leaves_it_and_stands_where_it_is_let_go")
- *What leaves a list for a slot of another item lands in that item.* The slot is filled first,
  and the list closes up over what left it then, so the items after it keep what they hold.
  #example("edit/lift.rs", "what_leaves_a_list_for_a_slot_of_another_item_lands_in_that_item")
  #example("edit/lift.rs", "what_leaves_a_list_for_a_slot_of_its_last_item_lands_there_too")
- *What leaves a call leaves its place there empty,* as a new call has it: a call reads what it
  takes by its place, so the arguments after it keep theirs. The check outlines the empty one
  until it is filled, or taken out where a call takes any number. An item leaves the list of a
  field, and what a socket holds leaves the socket.
  #example("edit/lift.rs", "what_leaves_a_call_leaves_its_place_there_empty")
- *What was typed and is carried to a slot becomes an entry with no name that both name.*
  #example("edit/lift.rs", "what_was_typed_and_is_carried_to_a_slot_becomes_an_entry_with_no_name_that_both_name")
- *Nothing is let go where it came from, nor inside or around it.*
  #example("edit/lift.rs", "nothing_is_let_go_where_it_came_from_nor_inside_or_around_it")
- *An item of a list let go on another item of it moves there, and names nothing.* The items
  between close up. Within one list a person means its order, so no entry is made and nothing
  comes out; a copy is still what the item holds, put in the other's place.
  #example("edit/lift.rs", "an_item_of_a_list_let_go_on_another_item_of_it_moves_there_and_names_nothing")
- *A copy is what was carried holds, and leaves where it came from as it was.* A plain value
  is its literal where an expression is taken, and what holds a hole is not copied.
  #example("edit/lift.rs", "a_copy_is_what_was_carried_holds_and_leaves_where_it_came_from_as_it_was")

- *A part of a value is named where it lies, and the value keeps it:* what a field of a
  value's own form holds is carried as the name of that part. On the canvas it goes back.
  #example("edit/hole.rs", "a_part_of_a_value_is_named_where_it_lies_and_the_value_keeps_it")

#snip("../polaroid_edit/src/drop/hole.rs", item("hole"), item("hollowed"), item("banded"), item("back"))

A node gives itself a hole where one of its args reads `{"$arg": ..}` and its `with` has the
value. A person makes one by carrying what a field holds to the rail of its card, and takes
it back by carrying what the rail gives to where the hole stands.

- *What a field holds, let go on the rail of its card, becomes a hole the node gives it.* The
  rail of another card takes it not, and what holds a hole becomes none.
  #example("edit/hole.rs", "what_a_field_holds_let_go_on_the_rail_of_its_card_becomes_a_hole_the_node_gives_it")
- *A hole is named after what its field named, or after the field,* with a number where the
  node has that hole already. An argument of a call is called as the chain writes it: `index`, and
  not the key the file has it under.
  #example("edit/hole.rs", "a_hole_is_named_after_what_its_field_named_or_after_the_field")
- *What a socket holds, let go where its hole stands, is put back, and the hole is gone.*
  #example("edit/hole.rs", "what_a_socket_holds_let_go_where_its_hole_stands_is_put_back_and_the_hole_is_gone")
- *What holds a hole is moved within what has it alone, and is not copied:* a hole, a name that
  hands one on, and what was typed around one. It is moved within the args of its node or
  within the body of its function, into no other node and no other entry, and not between the
  args of its node and what the node gives. A hole that the group of the card has is held to
  the card as well.
  #example("edit/hole.rs", "what_holds_a_hole_is_moved_within_what_has_it_alone_and_is_not_copied")
  #example("edit/hole.rs", "what_was_typed_around_a_hole_is_moved_within_its_card_and_within_its_function")
  Let go on the canvas or on the sidebar it goes back, with Alt held too: an entry made of it
  would take the hole along, and every `with` that gave the hole would go. A list or an object
  typed around a hole goes back where an expression is taken.
  #example("edit/hole.rs", "what_was_typed_around_a_hole_makes_no_entry_of_its_own")
  #example("edit/hole.rs", "a_value_typed_around_a_hole_goes_back_where_an_expression_is_taken")
- *A piece of a body, let go on its band, becomes a hole that every use is given:* the
  expression is a function from then on, and each place that names it gives the hole the
  piece, so nothing reads differently. The band of another expression takes it not.
  #example("edit/hole.rs", "a_piece_of_a_body_let_go_on_its_band_becomes_a_hole_that_every_use_is_given")
- *What every call gives a hole goes back where it stands, and what they give differently does
  not.* The expression is no function from then on, if it has no other hole.
  #example("edit/hole.rs", "what_every_call_gives_a_hole_goes_back_where_it_stands_and_what_they_give_differently_does_not")

#snip("../polaroid_edit/src/drop/entry.rs", item("held"), item("part"), item("named"), item("laid"))
#snip("../polaroid_edit/src/drop/kept.rs", item("Kept"), item("keep"), item("own"), item("whole"))

An entry without a name is an expression or a value as any other, listed in `ui.unnamed`: the
sidebar does not list it, and it goes once nothing names or places it (see
"What an edit takes along" above).

- *Two entries that one drop makes have a name each.*
  #example("edit/lift.rs", "two_entries_that_one_drop_makes_have_a_name_each")
- *A name let go on the canvas lays its chip there, and a copy is a new chip without a name.*
  The canvas of a group keeps its chips under the group.
  #example("edit/lay.rs", "a_name_let_go_on_the_canvas_lays_its_chip_there_and_a_copy_is_a_new_chip_without_a_name")
- *What was typed and is let go on the canvas becomes a chip without a name its slot names.*
  A name lifted out of a slot has its chip laid there, and the slot keeps it.
  #example("edit/lay.rs", "what_was_typed_and_is_let_go_on_the_canvas_becomes_a_chip_without_a_name_its_slot_names")
- *A chip without a name let go on the slot that names it is written back there.* The slot
  holds what the entry holds, as a copy of it would be, and the chip leaves the canvas of the
  slot, so the entry goes where nothing else names it: the way back of the rule above. A
  name of a person's stays the name its slot names.
  #example("edit/lay.rs", "a_chip_without_a_name_let_go_on_the_slot_that_names_it_is_written_back_there")
- *A chip let go on the sidebar is taken off the canvas, and its entry stays.*
  #example("edit/lay.rs", "a_chip_let_go_on_the_sidebar_is_taken_off_the_canvas_and_its_entry_stays")
- *What was typed and is let go on the sidebar becomes an entry of one's own that its slot
  names.* It is kept as on the canvas, but is not without a name and lies nowhere: the
  sidebar lists it. A copy leaves the slot as it was; a name that a person gave and a part of
  a value go back.
  #example("edit/lay.rs", "what_was_typed_and_is_let_go_on_the_sidebar_becomes_an_entry_of_ones_own_its_slot_names")
- *A name that no person gave, lifted out of a slot onto the sidebar, is listed from then on,*
  and its chip lies where it lay.
  #snip("../polaroid_edit/src/drop/entry.rs", item("owned"))
  #example("edit/lay.rs", "a_name_that_no_person_gave_lifted_out_of_a_slot_onto_the_sidebar_is_listed_from_then_on")
- *A chip without a name, let go on the sidebar, is listed under the name it was kept by.* That
  is how a person takes one for their own: it is no longer without a name, so it stays
  whatever names or places it, and the sidebar renames it as any entry.
  #snip("../polaroid_edit/src/drop/entry.rs", item("listed"))
  #example("edit/lay.rs", "a_chip_without_a_name_let_go_on_the_sidebar_is_listed_under_the_name_it_was_kept_by")

== Copy and paste

#snip(
  "../polaroid_edit/src/fragment.rs",
  item("Fragment"),
  item("copied", body: false),
)
#snip("../polaroid_edit/src/fragment/paste.rs", item("pasted", body: false))

A fragment is what a clipboard keeps: it is written as JSON and read again. `pasted` makes no
change itself: it returns the edit, several as one, that `apply` makes or refuses like any other.

- *A copy takes the nodes with every name they need, and nothing else:* the expressions and
  values they name, the groups of their cards, and what those name in turn.
  #example("edit/fragment.rs", "a_copy_takes_the_nodes_with_every_name_they_need_and_nothing_else")
- *A copy takes the nodes of a plugin's group too,* which no edit changes: a copy only reads. The
  holes stay as the group has them; to ungroup its card fills them.
  #example("edit/fragment.rs", "a_copy_takes_the_nodes_of_a_plugins_group_too")
- *A paste puts the names the file lacks, then adds the nodes under fresh ids.*
  #example("edit/fragment.rs", "a_paste_puts_the_names_the_file_lacks_then_adds_the_nodes_under_fresh_ids")
- *A copy keeps the id of its node, with a number from two where that is taken:* `tones_2`, and
  `tones_3` at the next paste, as a name that is taken is numbered.
  #example("edit/fragment.rs", "a_copy_keeps_the_id_of_its_node_with_a_number_from_two_where_that_is_taken")
- *A pasted name the file has is used where it is the same, and comes in under a free name
  otherwise,* `clean_2`, with everything pasted naming the new one. What named it is then no
  longer the same as the file's, and comes in anew as well.
  #example("edit/fragment.rs", "a_pasted_name_the_file_has_is_used_where_it_is_the_same_and_comes_in_under_a_free_name_else")
- *A paste uses what an earlier one brought, and so does what names it:* where `clean_2` is the
  same as what is pasted, it is used, and no `clean_3` comes in.
  #example("edit/fragment.rs", "a_paste_uses_what_an_earlier_one_brought_and_so_does_what_names_it")
- *A group is the same wherever its nodes lie:* what `ui` keeps of them, as their places, tags and
  stops, is not compared, and the file keeps its own.
  #example("edit/fragment.rs", "a_group_is_the_same_wherever_its_nodes_lie")
- *In the file it was copied from, a pasted name is what the file has under it by then.* A value
  that was changed since is used as it is, as the original uses it, and only what the file lacks
  by then is brought.
  #example("edit/fragment.rs", "in_the_file_it_was_copied_from_a_pasted_name_is_what_the_file_has_under_it_by_then")
- *A pasted wire follows a pasted node, or the node it read where it was copied, else it is let
  go.* In another list a node that has the id such a wire names may be another node. In a new
  group it is led to the input made for it.
  #example("edit/fragment.rs", "a_pasted_wire_follows_a_pasted_node_or_the_node_it_read_where_it_was_copied_else_it_is_let_go")
- *What is kept of a copied node is kept of its copy,* where both lie on the canvas of the file,
  as in a cut and a paste. The nodes of a group have no kept frames.
  #example("edit/fragment.rs", "what_is_kept_of_a_copied_node_is_kept_of_its_copy")
- *Nodes pasted as a new group get the ends that a group made of them has.* What they read of a
  node that is not copied is an input, and what none of them reads is an output. An end that was
  copied with them stays the end it is.
  #example("edit/fragment.rs", "nodes_pasted_as_a_new_group_get_the_ends_that_a_group_made_of_them_has")
- *An end of a group is not pasted into the file,* which has none: what read it is unwired.
  #example("edit/fragment.rs", "an_end_of_a_group_is_not_pasted_into_the_file")
- *A fragment is moved so that its top left lies where it is pasted,* its nodes as far from
  each other as they were. A node without a place gets none.
  #example("edit/fragment.rs", "a_fragment_is_moved_so_that_its_top_left_lies_where_it_is_pasted")
