// The chapter of the window: what it holds of a pipeline file, and what it shows of it.
#import "figures.typ": *

= The window <gui>

The crate `polaroid_gui` is the editor's window. It shows the nodes of a file as cards, wired and
ringed as a check found them, on a board that is panned and zoomed, with a bar over it, a sidebar
beside it and what there is to tell at its foot. A card is moved, laid open and closed, resized,
wired, kept, stopped and removed. Every change of the file goes one way, as an edit (@edit).

#snip("../polaroid_gui/src/lib.rs", part("pub use"))

== Keys

#snip("../polaroid_gui/src/keys.rs", item("Key"), item("Keys"), item("new", body: false), item("anew", body: false), item("follow", body: false), item("of", body: false))

A card is known by a key, a number given to its node when the file is opened. All that the
window keeps of a card, and the board that draws it, go by the key, so a node renamed is the same
card still, and two nodes of one id, which the core refuses, are two cards that a person can
tell apart and mend. A worker never sees a key: it is told of nodes by their ids.

- *Every node has a key of its own, in the file and in each group.*
  #example("gui/keys.rs", "every_node_has_a_key_of_its_own_in_the_file_and_in_each_group")
- *Through an edit a node that stays keeps its key, and a new one gets a key never used.* An
  edit says where each node of a list it changed stood before (@edit), and the keys follow
  that, so nothing is guessed from ids.
  #snip("../polaroid_gui/src/keys.rs", item("follow"))
  #example("gui/keys.rs", "through_an_edit_a_node_that_stays_keeps_its_key_and_a_new_one_gets_a_key_never_used")
- *A file that is opened gives its nodes keys that no card of the file before it has.* So nothing
  that the window or the board keeps of a card is taken for that of a card of the next file, the
  caret in its field among it.
  #example("gui/file.rs", "a_file_that_is_opened_gives_its_nodes_keys_that_no_card_of_the_file_before_it_has")

== What is shown

#snip("../polaroid_gui/src/shown.rs", item("Shown"))
#snip("../polaroid_gui/src/shown/card.rs", item("Card"))
#snip("../polaroid_gui/src/shown/ports.rs", item("Input"), item("Output"))
#snip("../polaroid_gui/src/shown/stands.rs", item("Status"))

`Shown` is what the canvas draws, and it is a result: `Shown::new` makes it from the file
and from what the workers told, and `after` makes it again after each edit and each answer,
so a view reads no file and asks no question. It grows with the nodes of the list shown and
not with their data. The list is the file's own, or that of a group (@gui-group).

#snip("../polaroid_gui/src/shown.rs", item("new", body: false), item("after", body: false))

- *What is shown after an edit or an answer is what is made anew, with the forms that still
  stand handed on.* The form of an open card is made of its block and its args alone, and of a
  long list it is the costliest thing shown, while most of what happens changes no args: an
  answer, a card moved, a row of a gallery. So the card that stood at a place hands its form to
  the one that stands there next, which keeps it where block and args are the same. The
  editor hands nothing on once a worker told what blocks it knows, as forms are made by those; a
  worker that tells just what is held changes nothing.
  #example("gui/shown.rs", "what_is_shown_after_an_edit_or_an_answer_is_what_is_made_anew")

- *A card is a tile where its node says, and stands where its node stands.* The place is the
  `x` and `y` of the node's `ui`; a `Spot` says where the node stands in its list, which is how
  an edit names it (@edit).
  #example("gui/shown.rs", "a_card_is_a_tile_where_its_node_says_and_stands_where_its_node_stands")
- *A node with no place lies a column right of what it reads, under the last there.* A file
  written by hand is drawn so, a source in the first column.
  #snip("../polaroid_gui/src/shown/places.rs", item("places"), item("columns"))
  #example("gui/shown.rs", "a_node_with_no_place_lies_a_column_right_of_what_it_reads_under_the_last_there")
- *Beside cards that have a place it lies clear of them:* right of what it reads, or left of what
  reads it, and under the last card of the column it falls in, however far down that is. An open
  card counts as large as it is. So lie a node that was added by hand to a file the editor
  wrote, and the ends of a new group.
  #example("gui/shown.rs", "beside_cards_that_have_a_place_it_lies_clear_of_them")
- *A node with no place is given one as its file is opened, and the file on disk stays as it is.*
  From then on every node of the window has a place, and no part of it asks what to do without
  one: a node that an edit adds with none is given it in that edit. The title has no star and
  it is no step of undo. The first save after an edit writes the places.
  #snip("../polaroid_gui/src/shown/places.rs", item("placed"), item("settled"))
  #example("gui/file.rs", "a_node_with_no_place_is_given_one_as_its_file_is_opened_and_the_file_on_disk_stays_as_it_is")
- *An edit moves no card it does not name,* on the canvas shown or on another. A wire that comes
  or goes lays no column anew.
  #example("gui/shown.rs", "an_edit_moves_no_card_it_does_not_name")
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
  #snip("../polaroid_gui/src/shown/stands.rs", item("stands"))
  #example("gui/shown.rs", "a_card_is_checked_or_faulty_as_its_node_was_found_and_one_that_waits_is_neither")
- *A node whose arg has no value yet has no ring and says which:* "\`k\` needs a value". What is
  still to fill in is no mistake. The check calls it a fault all the same, so a Run writes nothing
  and what reads the node is faulty.
  #example("gui/shown.rs", "a_node_whose_arg_has_no_value_yet_has_no_ring_and_says_which")
- *An empty place of a call is named by the call and the argument:* "\`clip\` needs its
  \`lower_bound\`", and "\`alias\` needs what it is called on" where the call has nothing before
  it. The names are those of the chain. The check holds no table of calls and names the place by
  its last key, so the command line says "\`input\` needs a value" with the place.
  #example("gui/shown.rs", "an_empty_place_of_a_call_is_named_by_the_call_and_the_argument")
- *A file refused as a whole still shows a card for each node, and its fault at the foot.*
  #example("gui/shown.rs", "a_file_refused_as_a_whole_still_shows_a_card_for_each_node_and_its_fault_at_the_foot")
- *Before a worker told anything, the cards are drawn with the ports the file wires.*
  #example("gui/shown.rs", "before_a_worker_told_anything_the_cards_are_drawn_with_the_ports_the_file_wires")
- *A card laid open is as large as its node says and no smaller than the least.* The `ui` of a
  node says `open`, and `w` and `h` once the card was resized; until then every card is of one
  size, but for a plot. A size is known before anything is laid out, so the board knows which
  cards are in view without building one.
  #snip("../polaroid_gui/src/theme.rs", item("card"))
  #example("gui/shown.rs", "a_card_laid_open_is_as_large_as_its_node_says_and_no_smaller_than_the_least")
- *A plot laid open has room for a figure that reads,* so until it is resized it is taller than
  other cards, by as much as a figure of the least size takes (@gui-gallery).
  #example("gui/shown.rs", "a_plot_laid_open_has_room_for_a_figure_that_reads")
- *A card shows the first frame its node gives, and says whether the file keeps it and whether
  its node is stopped.* A node that gives no frame shows none.
  #example("gui/shown.rs", "a_card_shows_the_first_frame_its_node_gives_and_says_whether_it_is_kept_and_stopped")

== The editor

#snip("../polaroid_gui/src/editor.rs", item("Editor"))
#snip("../polaroid_gui/src/editor/message.rs", item("Message"))
#snip("../polaroid_gui/src/told.rs", item("Told"), item("Collected"), item("take"))

All that the window holds is in `Editor`. The file is one `Document` behind a pointer, so a
question holds it and copies nothing. `told` is what the workers answered, and `shown` follows
from the two. The editor starts no process and opens no dialog: `open` and `update` return what
the program is to do, a question to a worker among it, and `update` takes an answer in, so every
rule of it is tested with a worker on the test's own thread, or with none. Of files it reads and
writes the pipeline file alone, at a path it is told.

#snip("../polaroid_gui/src/editor/open.rs", item("open", body: false), item("document", body: false))
#snip("../polaroid_gui/src/editor.rs", item("update"))
#snip("../polaroid_gui/src/editor/deed.rs", item("Deed"))

- *An editor first asks what surrounds the file, and then for a check of it.* Both are asked at
  once, and a worker answers them in turn.
  #example("gui/editor.rs", "an_editor_first_asks_what_surrounds_the_file_and_then_for_a_check_of_it")
- *No card is ringed before a check came, and a check of an older file rings until the
  newest.* A check brings back the revision of the file it is of. The newest check held is
  shown whatever file it is of, so while a number is dragged the rings follow the hand a few
  milliseconds behind and never go blank.
  #example("gui/editor.rs", "no_card_is_ringed_before_a_check_came_and_a_check_of_an_older_file_rings_until_the_newest")
- *The fault of a file refused as a whole is said at the foot of the window.*
  #example("gui/editor.rs", "the_fault_of_a_file_refused_as_a_whole_is_said_at_the_foot_of_the_window")
- *The foot says each kind of thing on a line of its own, and none hides another:* what became of a
  Run, why an edit was refused and why something else could not be done, as a Save, over why the
  worker is lost, over why no file is written. Of two things of one kind the newer is said.
  #snip("../polaroid_gui/src/editor/said.rs", item("Said"))
  #example("gui/editor.rs", "the_foot_says_each_kind_of_thing_on_a_line_of_its_own_and_none_hides_another")
- *What lies over the cards at the foot has a ground of its own:* what is said there, and the
  glass (@gui-glass). A press on either is not one on the card under it, and one on
  what is said takes the focus from a field all the same.
  #example("gui/editor.rs", "what_lies_over_the_cards_at_the_foot_has_a_ground_of_its_own")
- *A file for another Polars is taken for this one by a button at the foot,* "Take it for Polars
  0.55.2". The press is an edit of the version alone: the nodes are checked then, and those that
  this Polars does not read are red. Undo takes it back.
  #example("gui/editor.rs", "a_file_for_another_polars_is_taken_for_this_one_by_a_button_at_the_foot")
- *A kept frame of no node is let go of by a button at the foot,* "Let go of zz/frame", as no card
  stands for it. Where there are more, the button names the next.
  #example("gui/editor.rs", "a_kept_frame_of_no_node_is_let_go_of_by_a_button_at_the_foot")

== An edit

#snip("../polaroid_gui/src/editor/file.rs", item("make"))
#snip("../polaroid_gui/src/editor/ask.rs", item("ask"))
#snip("../polaroid_gui/src/told.rs", item("around"))

The file changes one way: a part of the window tells an `Edit` (@edit), and `make` applies it
to a copy, which replaces the document whole. What a person does to a card goes through
`edit` first, which makes of it what the cards of a stack share (@gui-stacks). The keys follow
where the nodes went. The colours of the tags are made to fit in the same edit (@gui-tags). An
edit says what it changed (@edit), and `make` goes by that alone. One of nothing is none. One of
`ui` alone, such as a move, is read by no check, so `revision` stays as it is and nothing is
asked for it. What surrounds the file, by which an edit is judged, is made from what the worker
knows; until it told, nothing surrounds it.

- *An edit that a check reads is followed by a check of the file as it stands.*
  #example("gui/editor.rs", "an_edit_that_a_check_reads_is_followed_by_a_check_of_the_file_as_it_stands")
- *An edit that comes while a check is out is checked at once, and no file twice.* The program ends
  the worker of the check that is out (@gui-program), so one that takes long, as of the path `/`
  on the way to a file, holds up nothing that is typed after it. Where each check takes longer
  than the next edit is away, an answer comes once the edits rest.
  #example("gui/editor.rs", "an_edit_that_comes_while_a_check_is_out_is_checked_at_once_and_no_file_twice")
- *A step back or forward while a check is out ends it too.* The check of the file it brings is
  asked, though the one held be of it, since what is asked is what ends the check that is out.
  #example("gui/editor.rs", "a_step_back_or_forward_while_a_check_is_out_ends_it_too")
- *A tile dragged is put where it was let go, in whole numbers, and nothing is asked.* The
  board tells the move once, at its release, and the canvas makes the edit of it: the `x` and
  the `y` of the node's `ui`, put as one.
  #snip("../polaroid_gui/src/canvas/put.rs", item("whole"))
  #example("gui/editor.rs", "a_tile_dragged_is_put_where_it_was_let_go_in_whole_numbers_and_nothing_is_asked")
- *An edit that is refused is said at the foot, and leaves the file as it was:* the very same
  document, not one equal to it.
  #example("gui/editor.rs", "an_edit_that_is_refused_is_said_at_the_foot_and_leaves_the_file_as_it_was")

== A tile

#snip("../polaroid_gui/src/card/tile.rs", item("tile"))
#snip("../polaroid_gui/src/canvas.rs", item("view"))

A closed card is a tile: a plate, under it the name of its block and its id, and beside the
plate a column of three controls. The plate bears an icon until it holds a figure. The canvas hands
the board a card for each node, with its ports spread evenly down the edges of its tile and a
ring in the colour of how its node stands; what the look of the window knows of a pipeline,
such as that colour, is in the window's own `theme`. A card holds no state of its own: what is
typed into a field of it is held by the editor, and what happens on it is a message of the card
(@gui-head).

#snip("../polaroid_gui/src/theme.rs", item("ring"))

- *A tile says the block and the id of its node.* A long id is cut in its middle, since an id is
  told from the next by how it ends as much as by how it starts.
  #example("gui/editor.rs", "a_tile_says_the_block_and_the_id_of_its_node")
- *A card is ringed pale green where its node is checked, and pale red where it is faulty.* A
  node that waits for a wire has no ring. The full colours are for a node that ran or failed.
  #example("gui/editor.rs", "a_card_is_ringed_pale_green_where_its_node_is_checked_and_pale_red_where_it_is_faulty")
- *What is wrong with a node is said while the cursor rests on its tile.*
  #example("gui/editor.rs", "what_is_wrong_with_a_node_is_said_while_the_cursor_rests_on_its_tile")
- *A plate without a figure bears a box on a line.* The icon is a small picture of a
  canvas: one tile, and a wire through it. The toolkit draws it, `icon` of `polaroid_iced`,
  from boxes and lines in the measure of the canvas, as large as the plate takes and a tile
  no wider than a third of it. The figure of a plot takes its place (@gui-gallery).
  #example("gui/group.rs", "a_plate_without_a_figure_bears_a_box_on_a_line")
  #figure(
    image("../target/tmp/iced-gui-icon/shot-vello_cpu.png", width: 80%),
    caption: [The icons on the plates: a table, the card of a group, and a limit.],
  )

- *The plate of a node that is switched off is pale,* on its tile and on its open card, with the
  icon or the figure on it. The controls beside the plate keep their colour, since they still take a
  press.
  #example("gui/card.rs", "the_plate_of_a_node_that_is_switched_off_is_pale")
- *A card shows the output its `ui` names, and says its block's help and whether it is on.*
  The `frame` of a node's `ui` names the output shown, and one the node has not is the first.
  The help is the doc comment of the block, which its schema carries. A node is off by a plain
  `false`, or by a name that a check resolved to it.
  #snip("../polaroid_gui/src/shown/card.rs", item("help"), item("shown"))
  #example("gui/shown.rs", "a_card_shows_the_output_its_ui_names_and_says_its_blocks_help_and_whether_it_is_on")

== The controls of a card, and the card laid open

#snip("../polaroid_gui/src/card/controls.rs", item("controls"))
#snip("../polaroid_gui/src/card/open.rs", item("open"))
#snip("../polaroid_gui/src/shown/card.rs", item("put", body: false), item("set"))

The three controls are the small table, which keeps the frame the card shows, the square,
which stops its node, and the arrow, which lays the card open or closes it. They stand at the
same place on a tile and on the open card, as the plate does, so a card does not jump under
the cursor when it opens. The open card has its id and the name of its block beside them, a
cross that removes its node, and under them its lines (@gui-head); its form and its table
come next. What a node's `ui` says with a tick is put as `true` and taken out again, so
a card that is closed and not stopped says nothing of either.

- *The arrow lays a tile open and closes the open card, and nothing is asked:* it is the `open`
  of the node's `ui`, which no check reads.
  #example("gui/card.rs", "the_arrow_lays_a_tile_open_and_closes_the_open_card_and_nothing_is_asked")
- *A double press lays a tile open and closes the open card,* anywhere on it that takes no
  press of its own.
  #example("gui/card.rs", "a_double_press_lays_a_tile_open_and_closes_the_open_card")
- *The small table keeps the frame its card shows and lets it go, and a check follows,* since
  `keep` is the file's and a check reads it.
  #example("gui/card.rs", "the_small_table_keeps_the_frame_its_card_shows_and_lets_it_go_and_a_check_follows")
- *The square stops its node in its `ui` alone, so nothing is asked.* A stop leaves the node
  and all below it out of what a Run asks (@gui-run).
  #example("gui/card.rs", "the_square_stops_its_node_in_its_ui_alone_so_nothing_is_asked")
- *A card that a stop leaves out has a quiet square.* It is in the tonal style where the node
  reads one that is stopped, or lies in or over a group with a stop, and filled where the node
  itself is stopped. A press on it stops the node itself, as on any square.
  #example("gui/group.rs", "a_card_that_a_stop_leaves_out_has_a_quiet_square")
- *A node that gives no frame has no table and no square, and its arrow keeps its place.*
  #example("gui/card.rs", "a_node_that_gives_no_frame_has_no_table_and_no_square_and_its_arrow_keeps_its_place")
- *The cross of an open card removes its node from the file.*
  #example("gui/card.rs", "the_cross_of_an_open_card_removes_its_node_from_the_file")
- *An open card is resized by its grip, in whole numbers, to no less than the least.* The
  board tells the size once, at the release.
  #example("gui/card.rs", "an_open_card_is_resized_by_its_grip_in_whole_numbers_to_no_less_than_the_least")
- *The least open card holds its id, a line and the head of its table.*
  #example("gui/open.rs", "the_least_open_card_holds_its_id_a_line_and_the_head_of_its_table")
- *A wire dragged to an input has it read the frame, and a right press on it unwires it.*
  #snip("../polaroid_gui/src/canvas/put.rs", item("wired"))
  #example("gui/card.rs", "a_wire_dragged_to_an_input_has_it_read_the_frame_and_a_right_press_on_it_unwires_it")
- *A control that is on is filled,* as the picture of a tile with a kept frame and a stopped
  node, and of an open card, shows.
  #example("gui/card.rs", "a_tile_with_a_kept_frame_and_a_stopped_one_and_an_open_card_are_pictured")

== The head and the lines of an open card <gui-head>

#snip("../polaroid_gui/src/card.rs", item("Message"), item("Typing"), item("update"))
#snip("../polaroid_gui/src/card/head.rs", item("head"))

A card tells what happens on it as a message of its own, which the canvas hands on with the
key of the card. Most of them are an edit. The others are of a field that is typed in, the
one thing of a card that the file does not hold: what is typed for an id before it is given,
kept with the edit it waits to make, or for an arg while it reads as no value (@gui-form).
Only one field has the focus, so the editor keeps one text with the key of its card, and no
state for each card.

- *An id typed is given with Enter, and what read its node reads it still.* The field is
  outlined as a warning while it holds another id than the node's.
  #example("gui/open.rs", "an_id_typed_is_given_with_enter_and_what_read_its_node_reads_it_still")
- *An id typed is given when its field is left too, and one that is refused is dropped then,* so
  the field shows the id again, and the foot says why. After Enter such an id stays in its field,
  to be mended.
  #example("gui/open.rs", "an_id_typed_is_given_when_its_field_is_left_too_and_one_that_is_refused_is_dropped_then")
- *Why the file refuses what was entered goes from the foot when its field is left,* as what was
  refused is dropped then. What is refused only as the field is left is said from then on, until the
  file is changed or another field is left. It is so for the fields of the sidebar too. What opens
  over the window takes such a reason away as well, since it leaves whatever field there is.
  #example("gui/open.rs", "why_the_file_refuses_what_was_entered_goes_from_the_foot_when_its_field_is_left")
- *A command is done to what is typed, as if its field were left:* a Save holds an id that is
  still in its field, and Undo takes it back. An id that is refused is not in the file, and the
  command is done without it, so a Save that writes takes the reason from the foot. A name typed
  for an entry or a tag is given with Enter alone.
  #example("gui/open.rs", "a_command_is_done_to_what_is_typed_as_if_its_field_were_left")
- *A press takes the focus from every field it is not on,* in its card, in another and in the
  sidebar. A slot and the canvas lie in layers, and hear of every press all the same (`apart`,
  @iced). A press beside what lies open over the window reaches no field (@gui-opened).
  #example("gui/open.rs", "a_press_takes_the_focus_from_every_field_it_is_not_on")
- *What opens over the window takes the focus from the field under it.* A right press is no press a
  field gives the focus up at, and a press on the lens is taken in a layer over the canvas. So the
  editor returns which widget is to have the focus once a message is taken in, and the program gives
  it: the board, which is no field, for the menu of the canvas and for the lens. The field is left
  then as at a press beside it: an id typed there is given, and a name that is not entered is
  dropped.
  #snip("../polaroid_gui/src/editor/focus.rs", item("focuses"))
  #example("gui/open.rs", "what_opens_over_the_window_takes_the_focus_from_the_field_under_it")
- *The switch of an open card switches its node off and on again.* Off is a plain `false`,
  and on takes `enabled` out of the node, since a node is on where its file says nothing.
  #example("gui/open.rs", "the_switch_of_an_open_card_switches_its_node_off_and_on_again")
- *A card whose node is always on has no switch:* that of a source, of a node with several outputs
  and of a group, as the core refuses to have them off (`always_enabled`, @core). One that a file
  has off all the same keeps its switch, so that it can be put right, and so does one whose block
  is not known.
  #example("gui/open.rs", "a_card_whose_node_is_always_on_has_no_switch")

#snip("../polaroid_gui/src/card/ports.rs", item("inputs"), item("outputs"))

Under the head an open card says what its block says of itself, and has a line for each
input and, where its node gives several frames, for each output. These lines scroll where the
card is too small for them. A press and a wheel on them are theirs alone, the wheel while the
card is selected (@gui-select): the card is dragged by its head and its plate.

- *An input of an open card picks the frame it reads from those of the other nodes.* An input
  that reads nothing is outlined as an error.
  #example("gui/open.rs", "an_input_of_an_open_card_picks_the_frame_it_reads_from_those_of_the_other_nodes")
- *The cross of an input unwires it,* as a right press on its port does. An input that reads
  nothing has none.
  #example("gui/open.rs", "the_cross_of_an_input_unwires_it")
- *Each of several outputs has a line whose name shows it and whose table keeps it.* The name
  of the output shown is filled, and the small table beside the plate is left out, since each
  line has its own.
  #example("gui/open.rs", "each_of_several_outputs_has_a_line_whose_name_shows_it_and_whose_table_keeps_it")
- *An open card says what its block says of itself,* as the picture of two open cards shows.
  #example("gui/open.rs", "an_open_card_says_what_its_block_says_of_itself_and_is_pictured")

== The form of an open card <gui-form>

#snip("../polaroid_gui/src/shown/form.rs", item("Form"), item("new"))

The form of a card is data before it is drawn: `polaroid_form` walks the schema of the block
and the args of the node, and gives a field for each place, the args as a whole first
(@form). A card has it only while it is open. A fault of the check that is about an arg is
said on the line of the nearest field, and one about no arg under the form.

#snip("../polaroid_gui/src/card/form.rs", item("form"))
#snip("../polaroid_gui/src/card/form/line.rs", item("line"))
#snip("../polaroid_gui/src/card.rs", item("labelled"))

- *An open card has a line for each field of its args, and a tile has no form.* A field is set
  in under the object it is of, and the controls of all lines stand in one column. Which of
  the lines are shown is told below.
  #example("gui/form.rs", "an_open_card_has_a_line_for_each_field_of_its_args_and_a_tile_has_no_form")
- *The controls of an open card keep their place when its lines outgrow it.* The room of the
  scroll bar at their right is kept whether it shows or not.
  #example("gui/form.rs", "the_controls_of_an_open_card_keep_their_place_when_its_lines_outgrow_it")
- *A field left out of the file shows its default, and is written once it is typed in.* The
  default is written quietly, and what was not touched stays left out, so a form that is only
  looked at changes nothing of its file.
  #example("gui/form.rs", "a_field_left_out_of_the_file_shows_its_default_and_is_written_once_it_is_typed_in")
- *A text that is null reads `null`,* as a number does, and one that is left out reads as its
  default or as nothing: the two differ in the file.
  #example("gui/form.rs", "a_text_that_is_null_reads_null")
- *What is wrong with an arg is said under the line of its field,* which is outlined as an
  error.
  #example("gui/form.rs", "what_is_wrong_with_an_arg_is_said_under_the_line_of_its_field")
- *Each field that has no value and must have one says so at once,* "needs a value", under its line.
  The form knows it by the schema, so nothing waits for the check, which finds one at a time.
  #example("gui/form.rs", "each_field_that_has_no_value_and_must_have_one_says_so_at_once")
- *A line keeps its field whatever is said under it.* A check follows each keystroke, so a fault
  comes and goes while a person types, and the focus and the caret stay.
  #example("gui/form.rs", "a_line_keeps_its_field_whatever_is_said_under_it")
- *The slot at the place of what is wrong is outlined as an error,* so that an argument deep
  in an expression shows where it is: the check says the place (@core), and a chain has many
  lines under the one line of its field.
  #example("gui/form.rs", "the_slot_at_the_place_of_what_is_wrong_is_outlined_as_an_error")

#snip("../polaroid_gui/src/shown/fold.rs", item("Turn"), item("Of"), item("Fold"), item("Listed"), item("folded"))
#snip("../polaroid_gui/src/shown/fold/walk.rs", item("listed"), item("add"))

A form is as long as what is set in it. Which lines a card shows is worked out with the form,
from what a person chose of each line, by the key of the card and what the line is of: a
field, or a group of fields; the choice is the window's own and in no file. A line that has lines under it has an arrow
beside its label, as a card has: the one to the left opens what the one down closes.

- *An object of many fields shows those that are set, and the rest once it is asked for.*
  Many is more than six. Its line has a button that says how many fields are left out and
  shows them, each where the schema has it, and hides them again; the button of the args as
  a whole is the last line of the form. A field is set where the file holds it, where it is
  missing, and where its schema pins it. An object of few fields shows them all, unless
  it stands by its default.
  #example("gui/fold.rs", "an_object_of_many_fields_shows_those_that_are_set_and_the_rest_once_it_is_asked_for")
- *An object that stands by its default offers its fields by the button, however few they are.* So
  the `options` that a file leaves out are opened at the same place of their line in every block.
  One that the file holds shows its few fields, also where it holds none of them.
  #example("gui/fold.rs", "an_object_that_stands_by_its_default_offers_its_fields_by_the_button_however_few_they_are")
- *A line is folded with all under it and says what is set there:* the fields that are set under
  it, and a list how many items it has. A list that is not set is folded until a person opens it.
  #example("gui/fold.rs", "a_line_is_folded_with_all_under_it_and_says_what_is_set_there")
- *A list of more than twelve items starts folded,* so a column of numbers is one line
  until it is opened, and a table of long lists is laid open as fast as a short one.
  #example("gui/fold.rs", "a_list_of_more_than_twelve_items_starts_folded_and_says_how_many_it_has")
- *The fields of a group stand under its word, which shows those set and offers the rest.* A
  schema names the group of a field with the mark `group`. The fields of no group stand
  first, then each group under its word, its fields together where the schema has others
  between them. The word has the arrow and the button of an object of many fields, however
  few its fields are, so the form of a plot is its figures, its layers, its title and four
  words. A field that its schema has `beside` the one before it stands on that one's line,
  each as many parts wide as its `span` says, one if it says none: a plot's `height` beside
  its `width`. The mark `note` is not drawn.
  #example("gui/fold.rs", "the_fields_of_a_group_stand_under_its_word_which_shows_those_set_and_offers_the_rest")
- *What holds the fault is shown whatever was folded,* a group as a line, so what is wrong is
  never out of sight.
  #example("gui/fold.rs", "what_holds_the_fault_is_shown_whatever_was_folded")

#snip("../polaroid_gui/src/card/form/control.rs", item("shown"), item("Dress"), item("control"), item("kinds"), item("ticks"), item("choose"), item("columns"), item("typed_as"))
#snip("../polaroid_gui/src/card/form/key.rs", item("key"))

One function draws a single value, in a well on a card and as code in a call (@gui-number).
Each control makes one edit: it puts a value at the place of its field. A text is put as it
is typed. A number, and what has no control of its own, is typed as text that is read:
each text that reads as a value is put with the keystroke that made it, and a text that does
not is kept beside the file, outlined as a warning, until the field is left.

- *A number typed is written with each keystroke that reads, and a check follows.*
  #example("gui/form.rs", "a_number_typed_is_written_with_each_keystroke_that_reads_and_a_check_follows")
- *What is typed and reads as no value is not written, and is dropped when its field is left.*
  #example("gui/form.rs", "what_is_typed_and_reads_as_no_value_is_not_written_and_is_dropped_when_its_field_is_left")
- *A number that may be null is null once its field is emptied,* as its cross makes it, on a
  card and in a call.
  #example("gui/form.rs", "a_number_that_may_be_null_is_null_once_its_field_is_emptied")
- *A tick writes whether it is set.*
  #example("gui/form.rs", "a_tick_writes_whether_it_is_set")
- *A pick writes the value of what is picked, also under an object left out,* which the edit
  makes on the way.
  #example("gui/form.rs", "a_pick_writes_the_value_of_what_is_picked_also_under_an_object_left_out")
- *A choice keeps the value it carries when its own name is taken,* as the level of a compression.
  #example("gui/form.rs", "a_choice_keeps_the_value_it_carries_when_its_own_name_is_taken")
- *A pick that holds none of what it offers reads what the file has there,* as JSON, on a card and
  in a call, so what the fault under its line is about is seen.
  #example("gui/form.rs", "a_pick_that_holds_none_of_what_it_offers_reads_what_the_file_has_there")
- *A choice that holds nothing reads a pale `pick` on a card,* so that it is seen as a place to pick,
  and `None` in a call. The word goes with the first letter typed.
  #example("gui/form.rs", "a_choice_that_holds_nothing_reads_a_pale_pick_on_a_card")
- *A place of several kinds has the pick of its kind on a card too,* before what it holds, and alone
  while it holds none: whether the panels of a plot share an axis is a flag or a word, and an end
  of an axis is a number or an expression. A kind that is picked puts what it starts from (@form).
  Where anything may stand there is no such pick: the tag after the field says what was read.
  #example("gui/form.rs", "a_place_of_several_kinds_has_the_pick_of_its_kind_on_a_card_too")
- *A chain goes under the pick of its kind where its line is too narrow for both,* and has the
  whole width of the line there.
  #example("gui/form.rs", "a_chain_goes_under_the_pick_of_its_kind_where_its_line_is_too_narrow_for_both")
- *In a field of several lines Enter begins the next,* and the field is as tall as what it
  holds: the text of a note.
  #example("gui/form.rs", "in_a_field_of_several_lines_enter_begins_the_next")
- *An edit of a part of a default writes that default whole with the change in it:* a tick on
  the one item of `descending`, which is left out, writes `[true]`.
  #example("gui/form.rs", "an_edit_of_a_part_of_a_default_writes_that_default_whole_with_the_change_in_it")
- *The plus of a list adds an item, and the cross of an item takes it out.* The list is put
  whole when an item is added, so one that stood by its default is written with it. A field
  that may be null has a cross too while it holds something, which makes it null. An item that
  is a slot has no number: before it stands a grip, which lifts it as a label lifts what its
  field holds, and it is as wide as its line (@gui-chain).
  #example("gui/form.rs", "the_plus_of_a_list_adds_an_item_and_the_cross_of_an_item_takes_it_out")
- *Several of a few values are a pick to a line on a card too,* each before the cross that takes it
  out, over a plus that adds the first not held (@gui-number). The list is put whole, so one that
  stood by its default is written with what is changed.
  #example("gui/form.rs", "several_of_a_few_values_are_a_pick_to_a_line_on_a_card_too")
- *The plus of a map adds an entry to name, and the cross of an entry takes it out.* The label
  of an entry is the field of its key, after the grip that lifts what the entry holds. A key that
  is typed is put with each keystroke, the map whole and each entry at its place. While an entry
  has no name the plus takes no press.
  #example("gui/form.rs", "the_plus_of_a_map_adds_an_entry_to_name_and_the_cross_of_an_entry_takes_it_out")
- *A name that another entry has is not written:* it is outlined as a warning until it is
  another, or until the field is left.
  #example("gui/form.rs", "a_name_that_another_entry_has_is_not_written")
- *A column is picked among those of the input, and what none of them has is typed whole,* in
  `pl.col` on a card and at any depth of an expression there. The columns are those the newest
  check found. A name is written at Enter or at a press on it, so no half of one is checked. What
  is typed and is part of no column's name is a name too, such as `^x.*$`. Where no columns are
  known, as in the sidebar, or nothing says which of several inputs they are of, the name is a
  field of text. So it is on the card of a group: what that gives its group may name a column that
  is made in there.
  #example("gui/form.rs", "a_column_is_picked_among_those_of_the_input_and_what_none_of_them_has_is_typed_whole")
- *The key of an entry is picked among the columns of the input* where the schema of the map marks
  which it reads (@form), as that of `rename` does: those that have no entry yet. The key of any
  other map is a field of text, as the `colours` of a plot, whose keys are values.
  #example("gui/form.rs", "the_key_of_an_entry_is_picked_among_the_columns_of_the_input")
- *The keys of a join are picked each among the columns of its own input,* as its schema marks
  them (@form).
  #example("gui/form.rs", "the_keys_of_a_join_are_picked_each_among_the_columns_of_its_own_input")
- *The rows of a table stay a list of lines whatever is typed in them:* a line for each row, and
  under it one for each cell after the field of its key. The plus of the rows adds a row, and
  the plus of a row a cell.
  #example("gui/form.rs", "the_rows_of_a_table_stay_a_list_of_lines_whatever_is_typed_in_them")
- *A field that holds nothing has no cross.* One that shows a default which is not null has
  one, since null is another value there.
  #example("gui/form.rs", "a_field_that_holds_nothing_has_no_cross")
- *What has no control of its own is typed as JSON:* a pair, an expression that reads as
  no call, and what the walk does not understand. An expression that reads is drawn as its chain
  (@gui-chain), and a name as it is written.
  #example("gui/form.rs", "what_has_no_control_of_its_own_is_typed_as_json")
- *The forms of two blocks are pictured,* for the eye.
  #example("gui/form.rs", "the_forms_of_two_blocks_are_pictured")

=== Numbers, and what anything may be <gui-number>

#snip("../polaroid_gui/src/card/form/control.rs", item("typed_as"))
#snip("../polaroid_gui/src/card/form/filler.rs", item("typed"), item("tag"))

Every field a number is typed in is one field: on a card, in an entry of the sidebar, in a
chip laid open, in a socket and in an argument of a chain. While it has the focus, the arrow
keys and the wheel over it move the number as the form crate says (@form): by one of its last
digit, by ten of that with Shift, by the step and within the bounds of its schema where it has
one. A closed chip has no handle; it is laid open and its field is used. Nothing is dragged
but Delay's wait on the bar.

Where the schema knows the type, the schema decides: a `3` typed into a field of text is
text, in a field of floats it is `3.0`, and a field of whole numbers refuses `3.5`. Where
anything may stand, what is typed is read as the form crate says (@form-any), and after the
field stands a tag that says what it was read as. A press on the tag reads the same
characters as the next thing they spell.

- *The arrow keys and the wheel move a number while its field has the focus.*
  #example("gui/number.rs", "the_arrow_keys_and_the_wheel_move_a_number_while_its_field_has_the_focus")
- *A number where anything may stand is moved too, and its tag turns it to a float and to
  text.*
  #example("gui/number.rs", "a_number_where_anything_may_stand_is_moved_too_and_its_tag_turns_it_to_a_float_and_to_text")

== The chain of an expression <gui-chain>

#snip(
  "../polaroid_gui/src/shown/chain.rs",
  item("Chain"),
  item("Line"),
  item("Call"),
  item("Arg"),
  item("new"),
)
#snip(
  "../polaroid_gui/src/shown/form.rs",
  item("under"),
  item("Part"),
  item("part"),
  item("below"),
  item("parts"),
  item("is_plain"),
)

An expression is drawn as a chain (@chain): a line for what it starts from, and a line for
each call after it. The chain is data before it is drawn, as the form is. A form has one for
each of its fields that takes an expression, and each argument of a call has a form of its
own, so a chain lies in a chain as deep as the expression goes. The fields of a form are a
list, as a card has a line for each, and what a call takes is a tree: a part is a field with
its form, from which the parts right under it are reached. The methods are Polars' own
(@builtins-methods) and the kernels of the plugins that loaded: their table is made anew
whenever a worker tells what it knows, and is handed to what reads a chain and what draws one.
What the picks of a method offer of them is made once with the table, and not at every draw.

#snip("../polaroid_gui/src/card/chain/state.rs", item("Chains"), item("Offers"), item("of"))

- *An expression is a line for each call, from what it starts from to its last.*
  #example("gui/chain.rs", "an_expression_is_a_line_for_each_call_from_what_it_starts_from_to_its_last")
- *The calls of a chain stand in the column of what it starts from,* and only what a call is given
  is set in: so no argument stands in the column of a call.
  #example("gui/chain.rs", "the_calls_of_a_chain_stand_in_the_column_of_what_it_starts_from")
- *Every line of a chain is as tall as the next,* one of words alone as one that holds a field or a
  sign.
  #example("gui/chain.rs", "every_line_of_a_chain_is_as_tall_as_the_next")
- *Where nothing stands, a chain is one line that is no call,* which is drawn as a pick of what
  to start from: a function, or a name of the file.
  #example("gui/chain.rs", "where_nothing_stands_a_chain_is_one_line_that_is_no_call")
- *A literal typed where a chain starts is put as Python writes it:* a number, `True`,
  `False`, `None` and a text in quotes are no words to pick a function by (@chain), so the
  pick offers the literal alone meanwhile, as `pl.lit(3)`, and Enter puts it, with no `pl.lit`
  picked first. A call typed whole is taken as well, `pl.col("a")`, and `round(2)` in the plus
  that calls a method (@chain), before any name that has its words. What is typed and offers
  nothing is none of these, and Enter puts nothing.
  #example("gui/chain.rs", "a_literal_typed_where_a_chain_starts_is_put_as_python_writes_it")
- *A field of a card that takes an expression shows its chain,* under the label of the field, set in
  as deep as the label is, as in a channel of a plot.
  #example("gui/chain.rs", "a_field_of_a_card_that_takes_an_expression_shows_its_chain")
- *An item of a list has no number, and is lifted by the grip before it.*
  #example("gui/chain.rs", "an_item_of_a_list_has_no_number_and_is_lifted_by_the_grip_before_it")
- *A kernel of a plugin that loaded is offered where a chain starts, and its call is put.* It
  is a function of its plugin, `utils.agg_slices`, among Polars' own; one that is refused is
  not offered.
  #example("gui/kernel.rs", "a_kernel_of_a_plugin_that_loaded_is_offered_where_a_chain_starts_and_its_call_is_put")
- *A call of a kernel is a line of its chain, with a field for each input and each kwarg,* by
  the names and the schema its plugin gave.
  #example("gui/kernel.rs", "a_call_of_a_kernel_is_a_line_of_its_chain_with_a_field_for_each_input_and_each_kwarg")

#snip("../polaroid_gui/src/card/chain.rs", item("chain"), item("link"), item("listed"))
#snip(
  "../polaroid_gui/src/card/chain/call.rs",
  item("on_line"),
  item("chosen"),
  item("sign"),
  item("view"),
)
#snip(
  "../polaroid_gui/src/card/chain/value.rs",
  item("Shape"),
  item("named"),
  item("shape"),
  item("drawn"),
  item("block"),
)

A line reads as Python writes it, and is drawn as near to that as what is edited allows: the
dot, the method under its full name in a pick that is outlined only under the cursor, and its
arguments in brackets, a comma between them. A value that is no expression is code as well: a
text in quotes, a number bare, a flag as `True` or `False`, a choice as the word the file has
for it, a list in square brackets, a tuple in round ones, an object as its fields after
their names, a map as its entries after their keys, a variant as its tag before what it
holds, and `None` where nothing is held. A field of code has no well, so it shows what
it lies on, and little room about what it holds (@iced). It is the field of a card in all but
its look: what is typed is read, put and kept as there (@gui-number). Lines stand close, and
after each stands its cross.

A value is drawn in two steps. Its shape says what it is, whatever its kind: what opens it,
its parts, and what closes it. Then the shape is set on one line, a comma between its parts,
or as a block: the line that opens it, its parts under it one step in, and what closes them.
A shape draws its parts as values themselves, so a list of objects of lists is drawn as deep
as it goes, and what a variant holds is of the shape of its tag: `pl.Struct([` opens on one
line, and `])` closes it. A call laid out is such a block of its arguments, a list of its
items, an object of its fields, and a variant of what it holds. Each thing a person does to a chain is one
`Put`: of the whole expression where a call comes or goes, and of the one argument where a
value is typed.

- *A call is on one line while each argument it shows is drawn there:* a text, a number, a
  flag, a choice, a call that is one such line itself, or a list, a tuple or a variant of
  these. A
  literal is typed bare, as Python takes a value where it wants an expression. A call that
  shows an argument which is more than that starts laid out: each argument on a line of its
  own after its name, and what is more than a line one step in under it.
  #example("gui/chain.rs", "a_call_is_on_one_line_while_each_argument_it_shows_is_drawn_there")
- *What is typed into a literal is put as the literal it reads as,* with each keystroke, and
  the field shows what was typed until it is left.
  #example("gui/chain.rs", "what_is_typed_into_a_literal_is_put_as_the_literal_it_reads_as")
- *A literal of nothing reads `None` until it is typed,* as an option that is left out does: the
  word is the placeholder of an empty field.
  #example("gui/chain.rs", "a_literal_of_nothing_reads_none_until_it_is_typed")
- *A literal that is a text stands in quotes, which are no part of its field:* `pl.lit("ab")`,
  as its line writes it. The field holds the text alone, so what is typed at its end is the
  end of the text, and the quotes stand while what it shows reads as a text: a number has
  none. A text that would read as something else is typed in quotes of its own (@chain).
  #example("gui/chain.rs", "a_literal_that_is_a_text_stands_in_quotes_which_are_no_part_of_its_field")
- *A value under a literal is the pill of its name,* as a name is wherever it stands, and no
  literal that is typed (@core). It is lifted, let go on and pressed twice as any pill.
  #example("gui/chain.rs", "a_value_under_a_literal_is_the_pill_of_its_name")
- *A flag of a call is the word `True` or `False`, and a press turns it.*
  #example("gui/chain.rs", "a_flag_of_a_call_is_the_word_true_or_false_and_a_press_turns_it")
- *A number of a call is typed in a field as wide as what it holds,* as the name of a column
  is.
  #example("gui/chain.rs", "a_number_of_a_call_is_typed_in_a_field_as_wide_as_what_it_holds")
- *A choice of a call is a pick as wide as what it holds, and puts what is picked.*
  #example("gui/chain.rs", "a_choice_of_a_call_is_a_pick_as_wide_as_what_it_holds_and_puts_what_is_picked")
- *What may be left out reads `None` until it is typed, and its cross puts nothing back.* The
  cross stands after what is held, and only while something is.
  #example("gui/chain.rs", "what_may_be_left_out_reads_none_until_it_is_typed_and_its_cross_puts_nothing_back")
- *A pill where an expression is taken has a cross after it, and something else is typed in its
  place.* So has a pill in a socket of a function, whose cross takes out what is given. A pill
  where a method takes a number or a text has none, as nothing may stand there: another is let go
  on it.
  #example("gui/chain.rs", "a_pill_where_an_expression_is_taken_has_a_cross_after_it_and_something_else_is_typed_in_its_place")
- *On the line of its call a list is its items, with a comma between them,* as Python takes
  any number of arguments: `.sort_by(pl.col("a"), pl.col("b"), …)`. A list that stands in a
  tuple has its brackets there.
  #example("gui/chain.rs", "on_the_line_of_its_call_a_list_is_its_items_with_a_comma_between_them")
- *What a call laid out holds is lifted by its grip, which stands close before it, and not by
  its name.* The grip is the six dots of a line of code (@iced): a space after the name of an
  argument, a field or an entry, and half a space before what it lifts, so that it reads as
  part of the value. A press on the name lifts nothing. What holds nothing has no grip, and
  stands a space after its name.
  #example("gui/chain.rs", "what_a_call_laid_out_holds_is_lifted_by_its_grip_which_stands_close_before_it_and_not_by_its_name")
- *What is typed where nothing stood keeps the focus when its grip comes.* The first letter puts a
  value there, and what holds a value has a grip.
  #example("gui/chain.rs", "what_is_typed_where_nothing_stood_keeps_the_focus_when_its_grip_comes")
- *An item of a list is let go on the grip of another as on the item.* The grip stands in
  the slot of what it lifts, in a chain and on a card, so the two are one place to let go, and
  the outline of the slot goes around both.
  #example("gui/chain.rs", "an_item_of_a_list_is_let_go_on_the_grip_of_another_as_on_the_item")
- *A place is one slot, whether what it holds is alone or laid out.* What a chain starts from is
  a slot of its own where the chain goes on from it. Alone it is what its place holds, and the
  slot of the place takes for it, with one outline. A chain laid out stands in the slot of its
  place, with its grip, as it does on one line: what is let go on its lines takes that place, and
  not the one around it.
  #example("gui/chain.rs", "a_place_is_one_slot_whether_what_it_holds_is_alone_or_laid_out")
- *A pill has no grip, and a chain that is laid out has its grip before its first line.* A
  pill lifts itself. A chain of more than a line has no line after its name to open on, so
  its grip stands one step in under the name, before what the chain starts from.
  #example("gui/chain.rs", "a_pill_has_no_grip_and_a_chain_that_is_laid_out_has_its_grip_before_its_first_line")
- *A list laid out is an item to a line, between its grip and its cross, over a plus that adds
  one.* The grip lifts what the item holds, and stands as close before it as that of an
  argument.
  An empty list is its brackets about its plus, on the line of its name.
  #example("gui/chain.rs", "a_list_laid_out_is_an_item_to_a_line_between_its_grip_and_its_cross_over_a_plus_that_adds_one")
- *An item that is no single value has no grip, and stands in its brackets.* An object, a
  list and a tuple are not lifted whole, so nothing stands before one that is an item.
  #example("gui/chain.rs", "an_item_that_is_no_single_value_has_no_grip_and_stands_in_its_brackets")
- *An object is its fields after their names, one step in under its own.* One that nothing
  stands before, as an item of a list or a tuple, stands in round brackets.
  #example("gui/chain.rs", "an_object_is_its_fields_after_their_names_one_step_in_under_its_own")
- *An object of the one field `inner` reads as what that field holds.* Polars wraps a time
  zone and a path so, and its schema says no more of that than the name: a time zone reads
  `"UTC"` as Python writes it, and not `inner="UTC"`. It is started and taken out as an
  object, by the plus after `None` and the cross of its line.
  #example("gui/chain.rs", "an_object_of_the_one_field_inner_reads_as_what_that_field_holds")
- *What holds nothing and is no single value reads `None` before a plus that starts it:* a
  list, a tuple and an object, from the least they can hold (@form).
  #example("gui/chain.rs", "what_holds_nothing_and_is_no_single_value_reads_none_before_a_plus_that_starts_it")
- *A variant is the pick of its tag before what it holds in brackets:* `Forward(None)` on a
  line, and laid out the fields of what it holds one step in under its tag. A tuple it holds
  has the brackets of its own.
  #example("gui/chain.rs", "a_variant_is_the_pick_of_its_tag_before_what_it_holds_in_brackets")
- *A data type that is named outright reads `pl.` and its name,* as Python has it: the file's
  tag `Literal` is the pick that reads `pl`, which offers the other ways to give a data type.
  A data type inside another is the file's word for it, `pl.List(Int64)`.
  #example("gui/chain.rs", "a_data_type_that_is_named_outright_reads_pl_and_its_name")
- *What a variant holds opens on the line of its tag and closes under its parts:*
  `pl.Struct([`, a field to a line, and `])`, as Python is written.
  #example("gui/chain.rs", "what_a_variant_holds_opens_on_the_line_of_its_tag_and_closes_under_its_parts")
- *A list that a variant holds takes an item by its plus, also where it holds nothing:*
  `pl.Struct([ + ])`. What a variant holds is laid out as it is anywhere in a call that is
  laid out.
  #example("gui/chain.rs", "a_list_that_a_variant_holds_takes_an_item_by_its_plus_also_where_it_holds_nothing")
- *A map is its entries after their keys, in braces, each before the cross that takes it
  out:* `"a": 1`, as Python writes a dict. A new key is written in the file: no chain
  names one, and on a card a map has a plus (@gui-form).
  #example("gui/kernel.rs", "a_map_is_its_entries_after_their_keys_in_braces_each_before_the_cross_that_takes_it_out")
- *Several of a few values are a pick to a line, over a plus that adds the first not held,*
  each pick before the cross that takes it out. On the line of a call they are the picks in
  square brackets.
  #example("gui/kernel.rs", "several_of_a_few_values_are_a_pick_to_a_line_over_a_plus_that_adds_the_first_not_held")
- *What takes any of several kinds is the pick of its kind before what it holds,* and a kind
  that is picked puts what it starts from (@form). While it holds nothing, the pick reads `None`.
  A pair of numbers and what the walk does not understand are typed as JSON, as on a card
  (@gui-form).
  #example("gui/kernel.rs", "what_takes_any_of_several_kinds_is_the_pick_of_its_kind_before_what_it_holds")
- *The cross of a line takes its call out and leaves what it was called on.*
  #example("gui/chain.rs", "the_cross_of_a_line_takes_its_call_out_and_leaves_what_it_was_called_on")
- *An expression of one line has the one cross of its place,* where that has one: the cross of
  the item, or of the field that may be null. Elsewhere, as in an entry of the sidebar, the
  line has the cross, which leaves nothing.
  #example("gui/chain.rs", "an_expression_of_one_line_has_the_one_cross_of_its_place")

#snip("../polaroid_gui/src/card/chain/state.rs", item("State"), item("Message"), item("update"))

- *The sign after a call lays its arguments out under their names, and folds them onto its
  line:* the arrows of a card (@gui-form), at the end of the line before its cross. Folded, an
  argument that is not drawn on a line is written there, and three dots say that the line
  leaves some out. A call that takes nothing has no sign. The choice is the editor's, and no
  file keeps it.
  #example("gui/chain.rs", "the_sign_after_a_call_lays_its_arguments_out_under_their_names_and_folds_them_onto_its_line")
- *A press on the three dots of a folded call lays it out, as its sign does.* On the line of another
  call they are no more than a text.
  #example("gui/chain.rs", "a_press_on_the_three_dots_of_a_folded_call_lays_it_out_as_its_sign_does")
- *On its line a call names each option that is not at its default,* after what it shows
  without a name: `.round(2, mode= HalfAwayFromZero)`. One that no line draws is three dots
  after its name, as `sort_options=…`, so a folded call hides nothing that a person set
  (@chain).
  #example("gui/chain.rs", "on_its_line_a_call_names_each_option_that_is_not_at_its_default")
- *A call of no inputs shows its first option without a name wherever its line draws it:*
  `.cast(pl.List(Int64), …)` as `.cast(pl.Int64, …)`. One that no line draws, as a `pl.Struct`
  with its fields, is three dots after its name. A list stays under its name, as Python takes it
  in brackets: `.struct.rename_fields(names=["a"])`.
  #example("gui/chain.rs", "a_call_of_no_inputs_shows_its_first_option_without_a_name_wherever_its_line_draws_it")
- *On its line a call names an option that has to be given and is not,* as a kwarg that its
  kernel requires: the fault under the chain names it, and the line shows where it is typed.
  #example("gui/kernel.rs", "on_its_line_a_call_names_an_option_that_has_to_be_given_and_is_not")
- *A call whose line is wider than its room starts laid out, until a person folds it.* The
  room is the layout's to know, so such a call is drawn both ways and the toolkit shows the
  one its room allows (@iced). What a person chose by the sign is kept, whatever the room.
  #example("gui/chain.rs", "a_call_whose_line_is_wider_than_its_room_starts_laid_out_until_a_person_folds_it")
- *A call that is changed where it is laid out stays laid out.* What its line shows may come
  to have the room, and a call that folded for it would hide what is being worked on. So a
  change made in a call that is laid out is told as the choice to lay it out, as a press on
  its sign is, and then as itself. The same holds for the chain of an argument, and for all
  that a call lies in.
  #example("gui/chain.rs", "a_call_that_is_changed_where_it_is_laid_out_stays_laid_out")
- *What is typed into a call its room laid out keeps the focus when that chooses it.* The
  first letter is such a change, so a call its room may lay out is drawn both ways also
  where it is chosen laid out, by the widget that chose for the room (@iced), whose tree
  stays.
  #example("gui/chain.rs", "what_is_typed_into_a_call_its_room_laid_out_keeps_the_focus_when_that_chooses_it")
- *A call alone on the line of an argument has the sign, and is laid out as the chain it is:*
  its lines one step in under the name, each before its cross, over the plus that adds a
  call. The sign after the name folds it onto the line again; for an item of a list, which has
  no name, it stands right of its lines, level with the first. The call has a sign of its own
  there, which lays its arguments out. A call on the line of another has no line of its own,
  and no sign.
  #example("gui/chain.rs", "a_call_alone_on_the_line_of_an_argument_has_the_sign_and_is_laid_out_as_the_chain_it_is")
- *A name alone in an argument has the sign as well, and takes a call once it is laid out.*
  #example("gui/chain.rs", "a_name_alone_in_an_argument_has_the_sign_as_well_and_takes_a_call_once_it_is_laid_out")
- *A call alone in a variant has its sign on the line of the variant:* at its end, and once the
  call is laid out after the bracket behind the tag, `OfExpr(`.
  #example("gui/chain.rs", "a_call_alone_in_a_variant_has_its_sign_on_the_line_of_the_variant")

#snip("../polaroid_gui/src/card/chain/state.rs", item("Way"), item("within"))

The file has no more of a call than its place, and that is not the call's own: an expression
is written from its last call inwards, so a call put on a chain moves each call before it, and
a node taken out of a list moves each node after it. What is chosen of a call is kept by the
way down to it instead: from the card or the entry it is in, by each field, call and argument
over it, and at a call by the name of its method and how many calls of that name stand before
it in its chain.

- *A call that is laid out stays so while calls come and go around it.* Of two calls of one
  name, what was chosen of the first is the second's once the first is taken out.
  #example("gui/chain.rs", "a_call_that_is_laid_out_stays_so_while_calls_come_and_go_around_it")
- *A call in an argument stays laid out while the chain around it grows.*
  #example("gui/chain.rs", "a_call_in_an_argument_stays_laid_out_while_the_chain_around_it_grows")
- *What is chosen of a call is its card's, whichever nodes come and go before it.*
  #example("gui/chain.rs", "what_is_chosen_of_a_call_is_its_cards_whichever_nodes_come_and_go_before_it")

#snip(
  "../polaroid_gui/src/card/chain/picks.rs",
  item("start"),
  item("methods"),
  item("other"),
  item("add"),
)

A method is picked in one step, by typing: its pick offers every method that is called the
same way under its full name (@chain), and narrows to those that have each word typed, so
`len_chars` leaves `str.len_chars` and `cat.len_chars`, the nearest first and of two alike the one
offered first. Enter and Tab take the first, a press any. The pick is the toolkit's, which keeps
what is typed in it (@iced).

- *The pick of a call puts another method in its place, on what it was called on.* It offers
  the methods that are called the same way: on an expression, or the functions.
  #example("gui/chain.rs", "the_pick_of_a_call_puts_another_method_in_its_place_on_what_it_was_called_on")
- *The plus under a chain is typed in to narrow the methods it offers, and calls the one
  picked* on the whole expression. An operator is taken for its method: `>` for `gt`.
  #example("gui/chain.rs", "the_plus_under_a_chain_is_typed_in_to_narrow_the_methods_it_offers_and_calls_the_one_picked")
- *The plus at the end of a line puts a call between it and the next.* The last line has none: the
  plus under it does the same.
  #example("gui/chain.rs", "the_plus_at_the_end_of_a_line_puts_a_call_between_it_and_the_next")

#snip("../polaroid_gui/src/shown/form.rs", item("told"))

What Polars says of a method (@builtins-methods) is held with its call, and what it says of
an argument is the help of that argument's field, in place of what Rust says of the type. A
part of an argument that Python takes as an argument of its own, as `descending` of the
options of `sort`, is found by its key.

- *A call holds what Polars says of its method and of each argument.*
  #example("gui/says.rs", "a_call_holds_what_polars_says_of_its_method_and_of_each_argument")
- *While Help is on, the pick of a call and its argument say what they are for:* the pick of
  the method under itself, and an argument on its field while it is on the line of its call,
  beside its name once it is laid out. An argument that is a chain says nothing over its calls.
  #example("gui/says.rs", "while_help_is_on_the_pick_of_a_call_and_its_argument_say_what_they_are_for")

== A Run <gui-run>

#snip("../polaroid_gui/src/toolbar.rs", item("Stage"))
#snip("../polaroid_gui/src/editor/ask.rs", item("stage"))
#snip("../polaroid_gui/src/editor/collect.rs", item("whole"), item("run"), item("collect"))
#snip("../polaroid_gui/src/shown.rs", item("stopped"))

A bar lies over the canvas (@gui-bar), and the end of its switch is the one button. A Run
collects the frames the file keeps and has its writers write, in the second worker, so a check
is answered while it goes (@work). What a collect gave is held in `Told` beside the check, and a card reads from
both how it stands and what its table shows.

- *The button reads Check until the newest file is checked, and then Run.* A file that is not
  checked is not run, and the check of it is asked already.
  #example("gui/run.rs", "the_button_reads_check_until_the_newest_file_is_checked_and_then_run")
- *A Run asks for every kept frame, but those of a node stopped or reading one.* Where the
  file has no fault, the writers the check found are asked with them, less those that are stopped
  or below a stop. What is stopped is found by the check, which lists every node by its path after
  the nodes it reads, so a stop inside a group holds under every card of it (@gui-group).
  #example("gui/run.rs", "a_run_asks_for_every_kept_frame_but_those_of_a_node_stopped_or_reading_one")
- *A Run of a file with a fault collects what is sound and writes nothing, and the foot names the
  node.* The check brings the writers of a Run or the fault that refuses it, as `polaroid run` asks
  it (@cli), so no directory holds files of two states of a pipeline. A Run, by the button or by
  Delay, still collects the kept frames for a look. The foot names the first faulty node by its path
  for as long as the file has one, and its card says what is wrong with it: that of a node inside a
  group is on the canvas of the group.
  #snip("../polaroid_gui/src/shown.rs", item("wrong"))
  #example("gui/run.rs", "a_run_of_a_file_with_a_fault_collects_what_is_sound_and_writes_nothing_and_the_foot_names_the_node")
- *A Run with nothing to collect and nothing to write asks nothing, and says so at the foot.* Where a
  fault holds the writers back, the foot names its node instead, and why a save failed stays. Rows
  are shown of kept frames alone, so a file that keeps none and writes none has nothing for a Run to
  do.
  #example("gui/run.rs", "a_run_with_nothing_to_collect_and_nothing_to_write_asks_nothing_and_says_so_at_the_foot")
- *While a collect is out the button reads Stop, and then Run again,* so no second Run is
  asked beside the first.
  #example("gui/run.rs", "while_a_collect_is_out_the_button_reads_stop_and_then_run_again")
- *When a collect comes, a page of each frame it gave is asked, from where the one held begins.*
  Where none is held it is the first page. A collect says of each frame how many rows it has and
  what its columns are; its rows stay in the worker, and the window holds one page of each.
  #example("gui/run.rs", "when_a_collect_comes_a_page_of_each_frame_it_gave_is_asked_from_where_the_one_held_begins")
- *A card whose node ran is ringed green and one that failed red, in the full colours,* where
  a check alone rings in the pale ones. A collect of an older file says nothing of the file
  shown, so an edit takes the full colours back to the pale ones of its check. A step back to
  the file of that collect brings them again (@gui-undo).
  #example("gui/run.rs", "a_card_whose_node_ran_is_ringed_green_and_one_that_failed_red_in_the_full_colours")
- *The node that failed is ringed red, and a card whose frame it kept from coming names it,* as in
  "bins: lengths don't match". The card of a group is red for a node inside it, and names it too.
  #example("gui/run.rs", "the_node_that_failed_is_ringed_red_and_a_card_whose_frame_it_kept_from_coming_names_it")
- *A node ran if it gave a frame, if it wrote, or if one that ran reads it,* a node switched off,
  which hands its rows on, among them. Where the writers of a Run did not all write, none is green,
  and the foot says why. A note gives nothing and never runs.
  #snip("../polaroid_gui/src/told.rs", item("ran"))
  #example("gui/run.rs", "a_node_ran_if_it_gave_a_frame_if_it_wrote_or_if_one_that_ran_reads_it")
- *The card of a group ran if a node inside it did.*
  #example("gui/group.rs", "the_card_of_a_group_ran_if_a_node_inside_it_did")
- *Why the writers of a Run did not write is said at the foot of the window.* It begins "The Run did
  not finish: ", and names the node that failed.
  #example("gui/run.rs", "why_the_writers_of_a_run_did_not_write_is_said_at_the_foot_of_the_window")
- *What the foot says of a Run goes with the next collect, and once the file is changed:* that it
  was stopped, that the plugins are others, or that there was nothing to run. Undo and Redo change
  the file as an edit does, and a frame that is kept inside a group card changes what a Run asks.
  #example("gui/run.rs", "what_the_foot_says_of_a_run_goes_with_the_next_collect_and_once_the_file_is_changed")

#snip("../polaroid_gui/src/shown/table.rs", item("Table"))
#snip("../polaroid_gui/src/card/table.rs", item("table"))
#snip("../polaroid_work/src/cell.rs", item("Cell"))

An open card ends in the table of the frame it shows, which is the toolkit's (@iced). The table
has the room of all its rows, up to half of the card under its head. The lines over it have the
rest and scroll in it, and what they do not fill is the table's too.

- *A taller card shows more rows of its table.*
  #example("gui/run.rs", "a_taller_card_shows_more_rows_of_its_table")
- *A kept frame that ran shows its rows on its open card.*
  #example("gui/run.rs", "a_kept_frame_that_ran_shows_its_rows_on_its_open_card")
- *A cell shows its value in full, as a copy holds it.* Polars shortens a number for a table in a
  terminal, and here `12345678.9` reads so and not `1.2346e7`. What is wider than its column ends
  in dots.
  #example("gui/run.rs", "a_cell_shows_its_value_in_full_as_a_copy_holds_it")
- *A column of numbers is set to the right, and decimals are numbers,* so their points stand under
  each other.
  #example("gui/run.rs", "a_column_of_numbers_is_set_to_the_right_and_decimals_are_numbers")
- *An open card whose frame is not kept shows its columns and no rows.* The columns are those
  the check found, so they are there before anything ran, and no line of words says to run.
  #example("gui/run.rs", "an_open_card_whose_frame_is_not_kept_shows_its_columns_and_no_rows")
- *The rows of an older file are shown faded, and its card is ringed as checked.*
  #example("gui/run.rs", "the_rows_of_an_older_file_are_shown_faded_and_its_card_is_ringed_as_checked")
- *The rows a table asks for are asked of the runner, with half a page before and after them,* so
  a notch of the wheel up or down asks for nothing most of the time. The page that comes takes the
  place of the one held.
  #example("gui/run.rs", "the_rows_a_table_asks_for_are_asked_of_the_runner_with_half_a_page_before_and_after_them")
- *The cells a table copies are asked of the runner, by the names of their columns.* A drag
  over a table selects cells, and Ctrl+C asks the runner for them as text (@work): the table
  holds a page of its rows, and the runner all of them. The program hands the answer to the
  system's clipboard, so the cells are pasted into another program as lines of tabs. They do
  not come onto the clipboard of the sidebar, which holds cards.
  #example("gui/run.rs", "the_cells_a_table_copies_are_asked_of_the_runner_by_the_names_of_their_columns")

== The modes <gui-modes>

#snip("../polaroid_gui/src/editor/collect.rs", item("Mode"), item("live"), item("waits"), item("is_collected"))

In every mode an edit is followed by a check at once. The modes differ in the collect that
follows: Live collects at once what open cards show and writes nothing, Delay asks a whole Run
once no edit came for its wait, and Manual asks nothing but by its button. What a mode would ask is
compared with what was collected of the file as it stands, so nothing is asked twice, and what was
let go can be asked again.

- *An editor starts in Manual, and collects nothing by itself.*
  #example("gui/mode.rs", "an_editor_starts_in_manual_and_collects_nothing_by_itself")
- *Choosing Live collects the kept frames that open cards show,* with no writer, as Live
  writes nothing anywhere. The one button is Manual's: in the other modes the end of the
  switch reads Manual.
  #example("gui/mode.rs", "choosing_live_collects_the_kept_frames_that_open_cards_show")
- *In Live an edit is collected once its check came, and nothing twice.*
  #example("gui/mode.rs", "in_live_an_edit_is_collected_once_its_check_came_and_nothing_twice")
- *In Live no rows are faded, and a table keeps them until its new page came.* What is faded
  says that nothing newer comes before Run, and in Live it comes by itself. The rows held of
  a frame are let go only when a collect of a newer file does not have the frame, so no table
  stands empty between a collect and its page.
  #example("gui/mode.rs", "in_live_no_rows_are_faded_and_a_table_keeps_them_until_its_new_page_came")
- *In Live the rows below a stop are faded once they are old,* as Live leaves out what is stopped
  and no newer ones come by themselves.
  #example("gui/mode.rs", "in_live_the_rows_below_a_stop_are_faded_once_they_are_old")
- *A collect adds to what was collected of the same file.* Live asks what open cards show, and a Run
  leaves out what is stopped. A card that neither asked for keeps its green and its rows, as the
  file they are of still stands.
  #example("gui/mode.rs", "a_collect_adds_to_what_was_collected_of_the_same_file")
- *In Live a card laid open is collected, though the file is as it was.*
  #example("gui/mode.rs", "in_live_a_card_laid_open_is_collected_though_the_file_is_as_it_was")
- *Beside Live stands how many reruns a second it manages, from a change to its last
  picture.* The editor reads no clock: after each thing that happened the program tells it how
  long the window has been open. A rerun begins when a change is asked about, or when the
  rerun before it ends with more to ask, and it ends when all of its collect is shown, its
  pictures too. The rate is the mean over the newest five, stands while nothing reruns, and
  is shown in Live alone, as no other mode reruns by itself.
  #snip("../polaroid_gui/src/editor/rate.rs", item("Rate"), item("clocked"), item("rate"), item("took"))
  #example("gui/gallery.rs", "beside_live_stands_how_many_reruns_a_second_it_manages_from_a_change_to_its_last_picture")
- *Beside Run stands how long the newest Run of all took, to its last picture.* It begins
  when the collect is asked, by the button or by Delay after its wait, and stands at the end
  of the switch in every mode, so each of the three says a time: Live its rate, Delay its
  wait, and the end the last Run.
  #example("gui/gallery.rs", "beside_run_stands_how_long_the_newest_run_of_all_took_to_its_last_picture")
- *In Delay a whole Run is asked once the wait for the newest file is over.* The wait is no
  state of the editor: it says how long it waits and for which file, the program around it
  sleeps that long and says which file it waited for, and a wait for a file that an edit has
  replaced counts for nothing.
  #example("gui/mode.rs", "in_delay_a_whole_run_is_asked_once_the_wait_for_the_newest_file_is_over")
- *Delay waits while a whole Run would ask for what was not collected yet:* after an edit, after it
  is chosen on a file that did not run, and after a stop is taken away. A Run that failed or did not
  write is not asked again by itself until the file is opened anew, as by its first Save, and where
  nothing is to run it waits for nothing.
  #example("gui/mode.rs", "delay_waits_while_a_whole_run_would_ask_for_what_was_not_collected_yet")
- *Stop ends the collect, the mode becomes Manual, and the window says what is gone.* Stop
  ends the runner's process, which is the one way to stop Polars, so all the runner held goes
  with it; the mode becomes Manual so that the same collect does not start again by itself.
  What the runner that was ended still tells is dropped by the program (@gui-files).
  #example("gui/mode.rs", "stop_ends_the_collect_and_the_mode_becomes_manual_and_the_window_says_what_is_gone")
- *Clear says the bytes held and gives them back, and the mode becomes Manual,* as after a Stop.
  #snip("../polaroid_gui/src/toolbar.rs", item("figures"), item("bytes"))
  #example("gui/mode.rs", "clear_says_the_bytes_held_and_gives_them_back_and_the_mode_becomes_manual")
  #example("gui/mode.rs", "bytes_are_said_in_the_unit_that_keeps_them_short")
- *What a Stop or a Clear let go is asked again once Live or Delay is chosen again.*
  #example("gui/mode.rs", "what_a_stop_or_a_clear_let_go_is_asked_again_once_live_or_delay_is_chosen_again")
- *While a collect is out, Clear takes no press,* so that it never ends a Run in the middle
  of writing: Stop comes first.
  #example("gui/mode.rs", "while_a_collect_is_out_clear_takes_no_press")
- *A pipeline that was run is pictured,* for the eye.
  #example("gui/mode.rs", "a_pipeline_that_was_run_is_pictured")

== The bar <gui-bar>

#snip("../polaroid_gui/src/toolbar.rs", item("view"), item("does"), item("pill"), item("title"), item("beside"))
#snip("../polaroid_gui/src/toolbar/mode.rs", item("modes"))

The bar has Names and Help at its left, and at
its right the switch of the modes, Clear, Undo and Redo, the files in one pill (New, Reset, Load and
Save), and last the sun or the moon. The switch is the toolkit's (@iced-switch): its stops glow
green for Live, amber for Delay and in the primary colour for Manual, Delay's stop reads its wait
and is dragged to set it (@iced-scrub), and its end is a button.

- *The bar reads from Names and Help to the files, and fits a window 800 wide.*
  #example("gui/bar.rs", "the_bar_reads_from_names_and_help_to_the_files_and_fits_a_window_800_wide")
- *No button of the bar moves when a text on it changes.* The bytes beside Clear and the end of
  the switch have the room of the longest they read, and the other stops are as wide as the end
  (@iced-switch). A time and a count of bytes are said in three figures, which keeps that room
  small: it holds a Run of up to 9999 seconds.
  #example("gui/bar.rs", "no_button_of_the_bar_moves_when_a_text_on_it_changes")
- *Choosing Manual runs nothing, and the end of the switch is its button then.* It reads what a
  press of it does: Check, Run, or Stop while a collect is out.
  #example("gui/bar.rs", "choosing_manual_runs_nothing_and_the_end_of_the_switch_is_its_button_then")
- *In Live and Delay the end of the switch reads Manual, also while a collect is out.* There a
  collect comes by itself, so a button that changed with it would change under the cursor.
  Choosing Manual ends nothing: what is out comes and is shown, and the end reads Stop until then.
  The shortcut of Stop is taken in every mode.
  #example("gui/bar.rs", "in_live_and_delay_the_end_of_the_switch_reads_manual_also_while_a_collect_is_out")
- *Check asks for no check beside the one that is out,* which is of the file as it stands.
  #example("gui/bar.rs", "check_asks_for_no_check_beside_the_one_that_is_out")
- *Delay's wait is dragged up to a minute at the most, and down to half a second at the least,*
  a tenth of a second a step.
  #snip("../polaroid_gui/src/editor/collect.rs", item("wait"))
  #example("gui/bar.rs", "delays_wait_is_dragged_up_to_a_minute_at_the_most_and_down_to_half_a_second_at_the_least")
- *Clear reads beside its name how much memory the runner holds,* in fine print, so the pill
  is one line as the others are.
  #example("gui/bar.rs", "clear_reads_beside_its_name_how_much_memory_the_runner_holds")
- *A figure on the bar stands on the line of the word it is beside,* though it is smaller: the
  bytes beside Clear, the reruns beside Live and the time beside Run.
  #example("gui/bar.rs", "a_figure_on_the_bar_stands_on_the_line_of_the_word_it_is_beside")
- *While Help is on, what the cursor rests on says what it is for.* The editor holds the one
  `Help` (@iced) and hands it to the bar and to every card: a button of the bar says the
  sentence of its command (@gui-commands), the three controls of a card, its id, its switch
  and its cross say a sentence written where they are drawn, and the label of a field says what its block's schema says of it (@form). The Help
  button itself says in two short sentences what Help does, and under them the shortcuts.
  #example("gui/bar.rs", "while_help_is_on_what_the_cursor_rests_on_says_what_it_is_for")
- *The Help button says which polaroid this is,* under the shortcuts: the version that
  `polaroid --version` prints.
  #example("gui/bar.rs", "the_help_button_says_which_polaroid_this_is")
- *While Help is on, the cross of a line of a form says what it does:* that it takes this out,
  or that it writes null.
  #example("gui/bar.rs", "while_help_is_on_the_cross_of_a_line_of_a_form_says_what_it_does")
- *The moon at the end of the bar turns the window dark, and the sun there light again.* The
  button shows the scheme a press gives. The editor holds the scheme, the rings of the cards
  are drawn in it, and the program asks the editor for the theme of the window; the file is
  not changed.
  #snip("../polaroid_gui/src/editor/view.rs", item("theme"))
  #example("gui/bar.rs", "the_moon_at_the_end_of_the_bar_turns_the_window_dark_and_the_sun_there_light_again")

== The files <gui-files>

#snip("../polaroid_gui/src/file.rs", item("File"), item("is_unsaved"), item("save"), item("asked"))

#snip("../polaroid_gui/src/editor/file.rs", item("replace"), item("load"), item("reset"), item("save"))

The editor holds the file as the disk has it: where it is written, the plugins allowed with
it, and the document as it was last read or written. New, Reset, Load and Save are the last
four buttons of the bar. The system's own dialogs ask which file to load and where to save, and
the program around the editor opens them, so the editor is told a path and nothing of a
dialog. New, Reset and Load are steps of undo (@gui-undo), so they ask nothing. Closing the window
discards what is not saved.

- *New opens an empty file with no place, and new workers are asked to open it.* The file has
  no nodes and is for the Polars the editor is built with. It is shown from the corner of the
  canvas, wherever the file before was read. Opening is the first thing asked, and the program
  starts both workers anew for it, so nothing of the old file is told to the new one.
  #snip("../polaroid_gui/src/file.rs", item("empty"))
  #example("gui/file.rs", "new_opens_an_empty_file_with_no_place_and_new_workers_are_asked_to_open_it")
- *A file that is loaded is opened in place of the one shown.* A dialog that is closed with
  no file picked changes nothing.
  #example("gui/file.rs", "a_file_that_is_loaded_is_opened_in_place_of_the_one_shown")
- *A file is shown with all its cards as it is opened, and Fit shows them again,* since the cards of
  a file may lie anywhere. The editor holds no view of the canvas then, and the board takes the one
  that shows them all (@iced). An empty canvas stays at its corner as the first cards come.
  #example("gui/file.rs", "a_file_is_shown_with_all_its_cards_as_it_is_opened_and_fit_shows_them_again")
- *Reset opens the file again as it lies on disk, and undo brings back what was not saved.* It is a
  load of the file's own place. The canvas stays where it is. A file with no place has nothing to go
  back to.
  #example("gui/file.rs", "reset_opens_the_file_again_as_it_lies_on_disk_and_undo_brings_back_what_was_not_saved")
- *Reset takes a press on a saved file too, and reads what another program wrote.* The window does
  not watch the disk, so it cannot know. A file that is gone is said, and what is open stays.
  #example("gui/file.rs", "reset_takes_a_press_on_a_saved_file_too_and_reads_what_another_program_wrote")
- *Another file begins a log of its own, and Reset goes on with the same.* New and Load are another
  session (@gui-log). A step back that brings the file before goes on with the log that is written.
  #example("gui/file.rs", "another_file_begins_a_log_of_its_own_and_reset_goes_on_with_the_same")
- *A file that does not read is said, and what is open stays,* so a file that did not read is
  never written over.
  #example("gui/file.rs", "a_file_that_does_not_read_is_said_and_what_is_open_stays")
- *Save takes no press until the file is changed, and writes it then.* An id that waits in its
  field is a change too. A file is unsaved while the document of the editor is not the very one
  last read or written, or while it was never on the disk.
  #example("gui/file.rs", "save_takes_no_press_until_the_file_is_changed_and_writes_it_then")
- *The title of the window says the folder of the file after its name:*
  `pipeline.json* — /data/north`, with the star while it is unsaved, and nothing of the program. A
  file with no place is `untitled*`.
  #snip("../polaroid_gui/src/file.rs", item("title"))
  #example("gui/file.rs", "the_title_of_the_window_says_the_folder_of_the_file_after_its_name")
- *A file that cannot be written says why and stays unsaved.*
  #example("gui/file.rs", "a_file_that_cannot_be_written_says_why_and_stays_unsaved")
- *A first Save that fails leaves the file with no place,* so the next Save asks for one again. A
  file takes its place once it is written there.
  #example("gui/file.rs", "a_first_save_that_fails_leaves_the_file_with_no_place")
- *A file that is not there yet is unsaved until Save writes it,* as one the program is started
  with.
  #example("gui/file.rs", "a_file_that_is_not_there_yet_is_unsaved_until_save_writes_it")
- *A file with no place is named by its first Save, and what was run stays.* Its plugins and its
  output directory are found from where it lies, so it is opened there anew and checked. What ran
  before had no relative source (@core), so it is what the file would give at its place. What was
  refused for want of a place is let go of, and the next Run asks it.
  #example("gui/file.rs", "a_file_with_no_place_is_named_by_its_first_save_and_what_was_run_stays")
- *Another file starts in Manual, and keeps what else is the window's own:* the wait of Delay, the
  scheme, Help, the sidebar and the clipboard. The cards, which names lie open, what was typed and
  all that the workers told go with the old file until undo opens it again. So a file that is only
  looked at is not run and writes nothing.
  #example("gui/file.rs", "another_file_starts_in_manual_and_keeps_what_else_is_the_windows_own")

== Undo <gui-undo>

#snip("../polaroid_gui/src/undo.rs", item("Step"), item("Undo"), item("step"), item("end"), item("go"))

Every edit replaces the file whole (@edit), so the file before it is kept by keeping its
pointer, with the keys its nodes had, its number, the canvas that was shown and what was selected
there. Undo swaps what stands with the newest of those, and redo swaps back. Pan, zoom and folds are
no part of a step: the canvas that is shown stays where it is, and one that is shown again is shown
whole where the window holds no view of it. All that changes a file is an edit, so every change is
undone: a value of a form, a wire, a card moved or removed. A Run, a Save and a Clear are no edits
and are not undone.

- *Undo brings back the file before the newest edit, and redo the edit again.*
  #snip("../polaroid_gui/src/editor/file.rs", item("make"))
  #snip("../polaroid_gui/src/editor/command.rs", item("go"))
  #example("gui/undo.rs", "undo_brings_back_the_file_before_the_newest_edit_and_redo_the_edit_again")
- *A step back shows the canvas the edit was made on, with what was selected there,* so the canvas
  is the one it changes, and a command that was meant for the selection finds it again. A step
  forward leads back to where the step back was taken.
  #snip("../polaroid_gui/src/editor/command.rs", item("stands"))
  #example("gui/undo.rs", "a_step_back_shows_the_canvas_the_edit_was_made_on_with_what_was_selected_there")
- *A step back or forward brings back the number of its file,* and what was told under that
  number is of the file again. A number is given once, to a file never seen, and the newest
  check and the newest collect are each of the number they were asked under. So a step back to
  the file of the newest collect shows what it gave, a step across edits of `ui` alone asks
  nothing, and a step to a file of another number asks for its check, whichever one is held.
  A value typed back by hand makes a file never seen, as the star of the title has it.
  #example("gui/undo.rs", "a_step_back_or_forward_brings_back_the_number_of_its_file")
- *Edits that put at one place, one after the other, are one step,* so a number that is
  dragged or a text that is typed is undone whole. An edit says the place it puts at (@edit).
  It is the place a person put at, also where a default is put whole before it (@gui-form). A form
  alone tells such edits.
  #example("gui/undo.rs", "edits_that_put_at_one_place_one_after_the_other_are_one_step")
- *A press, or a key after which something else is typed, ends the step, though the next edit puts
  at its place.* A button of the mouse, Enter, Tab, Home, End, the arrows to the sides and every key
  with Ctrl are such: a value typed whole over the last is a step of its own, and so is what is
  typed after a Save. The arrows up and down move a number, and end nothing. All that is picked,
  crossed or let go in a chain puts at the chain, so two picks would be one step by their place
  alone. The window tells the editor of every such press, whichever widget took it (@gui-program).
  #example("gui/undo.rs", "a_press_or_a_key_after_which_something_else_is_typed_ends_the_step_though_the_next_edit_puts_at_its_place")
- *What the hand does on the canvas is a step of its own.* The board tells a wire, a move and a new
  size once, when they are done. So is a command, whichever key, button or line of the menu told it.
  #example("gui/undo.rs", "what_the_hand_does_on_the_canvas_is_a_step_of_its_own")
- *Undo and redo are the editor's while a field has the focus, and the field shows the file
  again.* A field's own step back would be told as a text typed anew, and so be one more edit:
  a field that writes the file leaves the two keys to the window (@iced). Ctrl+Enter is the
  window's too: a field and a pick of code leave it. An id that is typed is given first, so a step
  back takes it back, and then no field holds what was typed.
  #example("gui/undo.rs", "undo_and_redo_are_the_editors_while_a_field_has_the_focus_and_the_field_shows_the_file_again")
- *A name that is typed and not entered is let go alone:* it is in no file, so the first Ctrl+Z
  takes it and the next one an edit. It is so for an entry, a kept copy and a tag, and for the
  letters of a pick (@iced).
  #example("gui/undo.rs", "a_name_that_is_typed_and_not_entered_is_let_go_alone")
- *What was selected in a field of a card is let go when undo takes its text back,* and the next
  key types at its end (@iced).
  #example("gui/undo.rs", "what_was_selected_in_a_field_of_a_card_is_let_go_when_undo_takes_its_text_back")
- *A field that writes nothing to the file keeps its own steps back:* in the search of the
  sidebar the two keys take back what was typed there, and no edit of the file.
  #example("gui/undo.rs", "a_field_that_writes_nothing_to_the_file_keeps_its_own_steps_back")
- *The search and the field of a new tag forget their steps when they are emptied,* by the
  cross and by Enter (@iced).
  #example("gui/undo.rs", "the_search_and_the_field_of_a_new_tag_forget_their_steps_when_they_are_emptied")
- *An edit after an undo forgets what was undone.*
  #example("gui/undo.rs", "an_edit_after_an_undo_forgets_what_was_undone")
- *An edit that leaves the file as it is written is none:* it is no step and forgets no step
  forward, the title gets no star, nothing is asked, and what the foot says stays. A wire drawn
  where it lies, a value put where it stands, as by Delete at the end of a number, and the
  release of a card that is gone are such edits.
  #example("gui/undo.rs", "an_edit_that_leaves_the_file_as_it_is_written_is_none")
- *Undoing back to what was saved makes the file saved again,* since unsaved is that the
  file is not the very one last written (@gui-files), and undo brings that very one back.
  #example("gui/undo.rs", "undoing_back_to_what_was_saved_makes_the_file_saved_again")
- *New, Reset and Load are steps too, and undo opens the file before again:* where it lies on disk,
  and unsaved if it was. New workers open it, so what a Run gave is gone. The plugins allowed are
  the window's, so one that was unloaded since stays unloaded.
  #snip("../polaroid_gui/src/editor/file.rs", item("stand"))
  #example("gui/undo.rs", "new_reset_and_load_are_steps_too_and_undo_opens_the_file_before_again")
- *Undo and Redo lie in the bar, and are pale while there is no step for them.* What is typed and
  not entered counts as one for Undo. A press of the button leaves the field, so a name goes with
  the press and the button takes back an edit; Ctrl+Z lets the name go alone.
  #example("gui/undo.rs", "undo_and_redo_lie_in_the_bar_and_are_pale_while_there_is_no_step_for_them")
- *A look is no step, and a step leaves every card and entry lying as it does.* To lay one open or
  to close it changes nothing of the pipeline: it takes no press of undo, and the way forward stays.
  The file keeps it all the same, so the title has its star. An entry that the step renames lies as
  it lay under that name. Nor does a look fit the colours of tags (@gui-tags), so it is no step in
  a file that gives a tag none.
  #snip("../polaroid_gui/src/editor/file.rs", item("look"))
  #example("gui/undo.rs", "a_look_is_no_step_and_a_step_leaves_every_card_and_entry_lying_as_it_does")
- *A node that undo brings back is the card it was,* with its key, so what the window keeps
  of a card by its key is its own again.
  #example("gui/undo.rs", "a_node_that_undo_brings_back_is_the_card_it_was")
- *The newest two hundred steps are kept.*
  #example("gui/undo.rs", "the_newest_two_hundred_steps_are_kept")

== The commands <gui-commands>

#snip("../polaroid_gui/src/command.rs", item("Command"), item("keys"), item("of"))
#snip("../polaroid_gui/src/command/lines.rs", item("line"))

#snip("../polaroid_gui/src/editor/command.rs", item("takes"), item("holds"), item("command"))

A command is what a person tells the editor to do, and each is one line of one table: its
name, its shortcut, and the sentence Help says of it. A button of the bar reads the name and
says the sentence, a key pressed is matched against the shortcuts, and Help lists them, so
nothing of a command is written in two places. The menu of the canvas lists the commands of
the selected cards from the same table (@gui-select). The table holds every command,
those of the clipboard too.

- *A shortcut is the key of its command, whichever case the key types.* A key and what is
  held with it are written as the table writes a shortcut, and looked up there. Redo has two,
  with `or` between them.
  #example("gui/command.rs", "a_shortcut_is_the_key_of_its_command_whichever_case_the_key_types")
- *A key that is no shortcut is no command.* The window takes a key for a command only
  where no widget took it for itself.
  #example("gui/command.rs", "a_key_that_is_no_shortcut_is_no_command")
- *A key that a field has for its text is no command while a field or a table has the focus.*
  Delete, Enter, Home, `K`, `S` and Ctrl+A, Ctrl+C, Ctrl+X and Ctrl+V write, select or move in a
  text, and a field does not take each of them at every press: Ctrl+X with nothing selected is left
  alone. So the window asks its widgets at the press whether one has the focus (`hear`, @iced). A
  shortcut that means nothing to a field, as Ctrl+S and F1, is a command wherever the caret is.
  #example("gui/command.rs", "a_key_that_a_field_has_for_its_text_is_no_command_while_a_field_or_a_table_has_the_focus")
- *A key is heard in the window itself: Enter opens or closes what is selected, and Ctrl+Enter runs
  the file, also from a field of a card.*
  #example("gui/command.rs", "a_key_is_heard_in_the_window_itself_enter_opens_or_closes_what_is_selected_and_ctrl_enter_runs_the_file_also_from_a_field_of_a_card")
- *Help lists the shortcut of every command that has one,* under what its button says.
  #example("gui/command.rs", "help_lists_the_shortcut_of_every_command_that_has_one")
- *Every command has a name of its own and says what it is for.*
  #example("gui/command.rs", "every_command_has_a_name_of_its_own_and_says_what_it_is_for")
- *A command that cannot be done now does nothing.* Its button takes no press and its key
  does nothing: Save of a file that is saved, Stop with no collect out, Clear with nothing
  held or in the middle of a Run, Reset of a file with no place, Undo and Redo with no step.
  #example("gui/command.rs", "a_command_that_cannot_be_done_now_does_nothing")
- *Run runs once the file is checked, and asks for nothing before.* It is Manual's
  button, whatever that reads, but for Stop, which is a command of its own: a key pressed
  twice never ends the Run it began.
  #example("gui/command.rs", "run_runs_once_the_file_is_checked_and_asks_for_nothing_before")
- *Stop and Clear end the runner only where they are taken.* The editor forgets what
  the runner told and returns its end, and the program ends the process.
  #example("gui/command.rs", "stop_and_clear_end_the_runner_only_where_they_are_taken")
- *What only the program can do is returned as a deed.* Load and the first Save each ask the system
  for a place, and Copy and Cut read the clock, which the editor does not reach.
  #example("gui/command.rs", "what_only_the_program_can_do_is_returned_as_a_deed")

== The sidebar <gui-sidebar>

#snip("../polaroid_gui/src/sidebar/state.rs", item("State"), item("Message"))

#snip("../polaroid_gui/src/sidebar.rs", item("Drawn"), item("view"))

#snip("../polaroid_gui/src/sidebar/list.rs", item("List"), item("line"), item("names"))

#snip("../polaroid_gui/src/sidebar/listed.rs", item("finds"), item("view"))

The sidebar is the pane on the left of the canvas, in the toolkit's split (@iced-split), and
lists what the file names: its expressions, those of them that have a hole as functions, its
values and its groups. It is read from the file each time it is drawn, so an edit, an undo or
another file needs nothing done for it; what the sidebar keeps of its own is whether it is
shown, what is searched for, whether the tags are listed, and a name or a value that is not done.

- *The sidebar lists what the file names in four lists, in the order of the file.*
  #example("gui/sidebar.rs", "the_sidebar_lists_what_the_file_names_in_four_lists_in_the_order_of_the_file")
- *An expression with a hole is listed as a function and not as an expression.*
  #example("gui/sidebar.rs", "an_expression_with_a_hole_is_listed_as_a_function_and_not_as_an_expression")
- *What no person named is not listed:* a name the editor made for a chip that was placed
  without one is in `ui.unnamed` of the file, and stays out of the lists.
  #example("gui/sidebar.rs", "what_no_person_named_is_not_listed")
- *The search narrows every list to what has every word in either case, and to what lies open.*
  The titles of the lists stay.
  #example("gui/sidebar.rs", "the_search_narrows_every_list_to_what_has_every_word_in_either_case_and_to_what_lies_open")
- *An entry that lies open is listed whatever is searched for.* So what the plus adds, what is
  renamed and what a card opens stay in sight.
  #example("gui/sidebar.rs", "an_entry_that_lies_open_is_listed_whatever_is_searched_for")
- *Names hides the sidebar and shows it again, and the canvas has its room.* Names is a
  command (@gui-commands), with Ctrl+B for its key, and its button is lit while the sidebar
  shows.
  #example("gui/sidebar.rs", "names_hides_the_sidebar_and_shows_it_again_and_the_canvas_has_its_room")
- *The plus of a list stays where it is, however long the lists grow.* The scroll bar lies in
  the room at the edge of the sidebar, which is kept while there is no bar, so no line is
  narrower for it.
  #example("gui/sidebar.rs", "the_plus_of_a_list_stays_where_it_is_however_long_the_lists_grow")
- *A name too long for its entry is cut in its middle, before the cross.* The sidebar is dragged
  wider by its edge.
  #example("gui/sidebar.rs", "a_name_too_long_for_its_entry_is_cut_in_its_middle_before_the_cross")
- *Another file keeps the sidebar as it is, shown or hidden.*
  #example("gui/sidebar.rs", "another_file_keeps_the_sidebar_as_it_is_shown_or_hidden")
- *A file with its names listed is pictured,* for the eye.
  #example("gui/sidebar.rs", "a_file_with_its_names_listed_is_pictured")

=== An entry <gui-entry>

#snip(
  "../polaroid_gui/src/sidebar/state.rs",
  item("open"),
  item("update"),
  item("is_open"),
  item("opens"),
)

#snip("../polaroid_gui/src/sidebar/entry.rs", item("view"), item("named"))

#snip("../polaroid_gui/src/sidebar/list.rs", item("put"), item("place"))

A line of a list is its entry: a grip, an arrow, the name, and a cross. What it does to the
file is an edit like any other (@edit), so it is undone like any other, and the sidebar
itself never writes the file: its `update` hands the edit to the editor.

- *The plus of a list adds an empty entry under a free name and lays it open.* It is
  `expression` or `value`, numbered where that is taken, and holds null.
  #example("gui/entry.rs", "the_plus_of_a_list_adds_an_empty_entry_under_a_free_name_and_lays_it_open")
- *A name let go on an empty entry is what the entry refers to.*
  #example("gui/entry.rs", "a_name_let_go_on_an_empty_entry_is_what_the_entry_refers_to")
- *The functions and the groups have no plus:* each is made of something else.
  #example("gui/entry.rs", "the_functions_and_the_groups_have_no_plus")
- *The arrow of an entry lays it open and closes it, and so does a double press on its
  name.* Open, its name is in a field.
  #example("gui/entry.rs", "the_arrow_of_an_entry_lays_it_open_and_closes_it_and_so_does_a_double_press_on_its_name")
- *An entry laid open is kept in the file, so a rename and an undo leave it open.* It is in the
  `ui` of the file, under `open` and its name, as a card keeps that it is laid open. So the next
  window shows it open too, laying it open is no step of undo (@gui-undo), and nothing is checked for
  it.
  #example("gui/entry.rs", "an_entry_laid_open_is_kept_in_the_file_so_a_rename_and_an_undo_leave_it_open")
- *A name typed and entered renames the entry wherever it is used.* Until Enter the field is
  outlined as a warning, and the file is as it was.
  #example("gui/entry.rs", "a_name_typed_and_entered_renames_the_entry_wherever_it_is_used")
- *A name that is refused stays in its field with the reason at the foot, and leaving the field
  drops it.* The reason is that of the edit (@edit): the name is empty, something of the file has
  it, or a group would have the name of a block or a dot in it. A value and an expression may be
  called as a block is.
  #example("gui/entry.rs", "a_name_that_is_refused_stays_in_its_field_with_the_reason_at_the_foot_and_leaving_the_field_drops_it")
- *The cross of an entry deletes it, and undo brings it back.* It asks nothing first, and
  what used the entry is left naming what is not there, which the check says.
  #example("gui/entry.rs", "the_cross_of_an_entry_deletes_it_and_undo_brings_it_back")
- *A list is in the order of the file or by name, which the file keeps* in its `ui`, under
  `sorted` and the title of the list, so the next window lists it the same.
  #example("gui/entry.rs", "a_list_is_in_the_order_of_the_file_or_by_name_which_the_file_keeps")
- *An entry dragged by its grip onto another line takes its place in the file.* The line the
  cursor is on is outlined while the drag lasts. It is carried as anything is (@gui-carry), and the
  rule of a drop has the line (@edit-drop).
  #example("gui/entry.rs", "an_entry_dragged_by_its_grip_onto_another_line_takes_its_place_in_the_file")
- *An entry that was let go elsewhere, or sent back, moves in no list.*
  #example("gui/entry.rs", "an_entry_that_was_let_go_elsewhere_or_sent_back_moves_in_no_list")
- *No entry is dragged in a list by name, or while something is searched:* neither shows the
  order of the file, which a drag changes.
  #example("gui/entry.rs", "no_entry_is_dragged_in_a_list_by_name_or_while_something_is_searched")
- *An entry laid open and one whose name is typed anew are pictured,* for the eye.
  #example("gui/entry.rs", "an_entry_laid_open_and_one_whose_name_is_typed_anew_are_pictured")

=== An open entry <gui-open-entry>

#snip("../polaroid_gui/src/sidebar/open.rs", item("view"), item("used"))

#snip("../polaroid_gui/src/shown/form.rs", item("any"), item("chained"))

Under the line of an open entry lies what it holds and who uses it. A value is edited in the
form of an open card (@gui-form): the form is drawn of a place of the file, which for a card
is the args of its node and for a value the value itself, and under no schema the walk
offers what the value's own shape has (@form). An expression is that form under the schema
of an expression, which is its chain alone (@gui-chain). The form of each value and each
expression is made when what is shown is made, as a card's is.

- *An open value is a form of what it holds, and what is typed there is written.*
  #example("gui/value.rs", "an_open_value_is_a_form_of_what_it_holds_and_what_is_typed_there_is_written")
- *A new value holds null and becomes what is typed into it as JSON.*
  #example("gui/value.rs", "a_new_value_holds_null_and_becomes_what_is_typed_into_it_as_json")
- *A value that is a list has a line for each item.*
  #example("gui/value.rs", "a_value_that_is_a_list_has_a_line_for_each_item")
- *An open entry says who uses it, each once:* a node of the file by its id, an expression, a
  value or a group by its name.
  #example("gui/value.rs", "an_open_entry_says_who_uses_it_each_once")
- *A use inside a group is a use by the group.* The entry names the group, and not the node in it,
  whose id another list may have as well. The chip rings the cards of the group.
  #example("gui/value.rs", "a_use_inside_a_group_is_a_use_by_the_group")
- *An open value and an open expression are pictured,* for the eye.
  #example("gui/value.rs", "an_open_value_and_an_open_expression_are_pictured")

=== A chip on the canvas <gui-chips>

#snip("../polaroid_gui/src/shown/chip.rs", item("Chip"), item("chips"))
#snip("../polaroid_gui/src/canvas.rs", item("Lies"))
#snip("../polaroid_gui/src/canvas/chip.rs", item("bounds"), item("view"))

An expression or a value lies on the canvas as a chip where the file says so: under its name
in `ui.chips`. A chip is a card of the board as the card of a node is, so it is raised, selected
and zoomed as one, and the board tells of each by what lies there: the key of a card, or the name
of a chip. A chip that is closed is not dragged by the board: a press on it lifts it, and let go
on the canvas it lies as far off as the cursor went, or is used where a slot takes it
(@gui-carry). One laid open is dragged by its edge and carried by its head, and a press and a
wheel on its form are the form's, as on the lines of a card.

- *An expression and a value the file places lie on the canvas as chips.* A place under a
  name the file does not have is no chip.
  #example("gui/chip.rs", "an_expression_and_a_value_the_file_places_lie_on_the_canvas_as_chips")
- *A chip is as wide as what it shows, and no wider than a tile.*
  #example("gui/chip.rs", "a_chip_is_as_wide_as_what_it_shows_and_no_wider_than_a_tile")
- *A name too long for its chip is cut in its middle, and leaves a value half of the room.* What
  the one does not need the other has, and the dots of its tags keep their room.
  #example("gui/chip.rs", "a_name_too_long_for_its_chip_is_cut_in_its_middle_and_leaves_a_value_half_of_the_room")
- *A value chip shows its name and what it holds, and an expression its name alone:* a tile
  and a pill. A right press picks its tags, as on its entry (@gui-tags).
  #example("gui/chip.rs", "a_value_chip_shows_its_name_and_what_it_holds_and_an_expression_its_name_alone")
- *A chip says nothing more while the cursor rests on it.* The cards that use its entry are ringed,
  and what is too long for the chip is read where it is laid open.
  #example("gui/chip.rs", "a_chip_says_nothing_more_while_the_cursor_rests_on_it")
- *A double press on a chip lays its entry open on the canvas, where it is edited.* Which
  entries are open is in the file, so an entry is open in both at once, with one form and
  one text that is typed and not yet written.
  #example("gui/chip.rs", "a_double_press_on_a_chip_lays_its_entry_open_on_the_canvas_where_it_is_edited")
- *A selected chip goes along with a card that is dragged, and Delete takes it off the canvas.*
  Its entry stays, and the sidebar lists it. One without a name goes if nothing uses it, and
  else it stays under its pill.
  #example("gui/chip.rs", "a_selected_chip_goes_along_with_a_card_that_is_dragged_and_delete_takes_it_off_the_canvas")
- *A chip laid open is carried by its head as a closed one by its face.* Let go on a slot it
  is used there, and on the canvas it lies there; a double press on its head closes it. Under
  its head it is a form, which is not what carries it.
  #example("gui/carry.rs", "a_chip_laid_open_is_carried_by_its_head_as_a_closed_one_by_its_face")
- *The cards that use the chip the cursor is on are ringed, itself or through a name.* The
  ring is one more mark around the card (@gui-glass), in the colour of the chip's first tag or
  in the primary colour where it has none. A card uses a name where its args, its `enabled`
  or what it gives a hole names it, or names an entry that does, however far. The card of a
  group uses what a node in it uses. Nothing is ringed while something is carried.
  #snip("../polaroid_gui/src/canvas/peek.rs", item("using"), item("hue"), item("is_among"))
  #example("gui/chip.rs", "the_cards_that_use_the_chip_the_cursor_is_on_are_ringed_itself_or_through_a_name")

=== What the cursor carries <gui-carry>

#snip("../polaroid_gui/src/carry.rs", item("Lifted"), item("Message"), item("Held"), item("State"), item("update"))

A person carries a name to where it is to be used: an entry of the sidebar by its grip, a chip
by its face, a name that a field holds by its pill, and what was typed into a field by the
label of its line, or by its grip where it is an item of a list or a part of a call that is
laid out. The press alone carries nothing: what was pressed on is lifted once the
cursor has moved a few points with the button down, and from then on the cursor shows it, a
little away from itself so that what it is on stays in sight. Where it is let go, each place
under the cursor that takes it is asked, the innermost first, and the rule of a drop says what
follows (@edit-drop). Let go where nothing takes it, inside the window or out of it, it goes back,
and so it does at Escape and when the window loses the focus.

#snip("../polaroid_gui/src/editor/carry.rs", item("carried"))

- *A chip let go on a field is used there, and what was typed lies beside the card:*
  to the right of it, as a chip without a name.
  #example("gui/carry.rs", "a_chip_let_go_on_a_field_is_used_there_and_what_was_typed_lies_beside_the_card")
- *What was typed goes a step on where a chip lies there already,* right and down, as a card
  that is pasted on another does (@gui-select).
  #example("gui/carry.rs", "what_was_typed_goes_a_step_on_where_a_chip_lies_there_already")
- *A chip let go on the canvas went as far as the cursor, the selected ones with it, and on the
  sidebar it is taken off.* An entry carried from the sidebar lies where the cursor shows it. Its
  entry stays, and nothing is checked for either.
  #example("gui/carry.rs", "a_chip_let_go_on_the_canvas_went_as_far_as_the_cursor_the_selected_ones_with_it_and_on_the_sidebar_it_is_taken_off")
- *What is let go on the card of a node, and on no slot of it, goes back.* The board says
  which card lies under the cursor (@iced), and the card of a node, tile or laid open, is not
  canvas: a hand that slips on a card changes nothing.
  #example("gui/carry.rs", "what_is_let_go_on_the_card_of_a_node_and_on_no_slot_of_it_goes_back")
- *A note is canvas, and a chip let go on one lies there.*
  #example("gui/carry.rs", "a_note_is_canvas_and_a_chip_let_go_on_one_lies_there")
- *What is let go on a chip, and on no slot of it, goes back, unless it is that chip or moves it.* A
  chip is no canvas, closed or laid open; one that is moved by less than its own width lies on
  itself at the release, and is moved. A chip that is carried takes the selected along where it is
  one of them, so let go on one of those it moves them all; a copy takes none along, and goes back
  there.
  #example("gui/carry.rs", "what_is_let_go_on_a_chip_and_on_no_slot_of_it_goes_back_unless_it_is_that_chip_or_moves_it")
- *What is let go on the canvas of a group goes back.* The chips lie among the file's own cards
  alone, so one laid from a group would be seen nowhere.
  #example("gui/carry.rs", "what_is_let_go_on_the_canvas_of_a_group_goes_back")
- *What a field holds, let go on the sidebar, is an entry of the file that the field names.*
  That is how an expression written in a card is given a name: it is kept under a free name,
  which the sidebar lists and renames as any entry, and the field holds its pill. With Alt
  the field stays as it was. A name goes back, as it is listed there already (@edit), and so
  does what holds a hole (@edit-drop).
  #example("gui/carry.rs", "what_a_field_holds_let_go_on_the_sidebar_is_an_entry_of_the_file_that_the_field_names")
- *An entry carried by its grip onto the canvas lies there as a chip.* Let go on another line
  of its list, it takes that place as before (@gui-entry).
  #example("gui/carry.rs", "an_entry_carried_by_its_grip_onto_the_canvas_lies_there_as_a_chip")
- *A press that does not move carries nothing.*
  #example("gui/carry.rs", "a_press_that_does_not_move_carries_nothing")
- *What is let go outside the window goes back, and the next press drops nothing.*
  #example("gui/carry.rs", "what_is_let_go_outside_the_window_goes_back_and_the_next_press_drops_nothing")
- *What is carried goes back when the file changes under it,* as by Delete or Ctrl+Z pressed
  meanwhile: the place it was lifted from may be another's then.
  #example("gui/carry.rs", "what_is_carried_goes_back_when_the_file_changes_under_it")
- *With Alt held, a drop is a copy of what the name holds,* and the name is used nowhere new.
  #example("gui/carry.rs", "with_alt_held_a_drop_is_a_copy_of_what_the_name_holds")

#snip("../polaroid_gui/src/card/form/slot.rs", item("slot"), item("handle"), item("token"), item("lifts"))

A slot is a place of a form that takes an expression or a value: a field that is not a list
or an object of other fields, an argument of a call, and what a longer chain starts from.
The whole of an entry is one while the entry is empty, and a field takes an expression where
its schema is Polars' expression. While something is carried, each slot asks the rule of a drop
whether it would take it, which changes nothing.

- *While something is carried, it is pictured, and Escape sends it back unchanged.* The
  cursor shows it, and each slot that takes it is outlined.
  The one the cursor is on is veiled in the same colour: where several lie in one another, the
  innermost takes the drop.
  #example("gui/carry.rs", "while_something_is_carried_it_is_pictured_and_escape_sends_it_back_unchanged")
- *A name let go on what a chain starts from takes the place of that alone,* a call as `pl.col` as
  well as a name, and the calls after it stay. A start with no call after it is the whole of its
  field, and is taken by the slot of that.
  #example("gui/carry.rs", "a_name_let_go_on_what_a_chain_starts_from_takes_the_place_of_that_alone")
- *Escape closes what lies open and sends back what is carried or dragged.* The menu of the canvas,
  the picker of tags and the list of the lens close, a carry ends, and the board drops a drag of a
  card or of a wire. An entry dragged by its grip keeps its line. It is one message of the editor,
  told by the window whatever took the key.
  #example("gui/carry.rs", "escape_closes_what_lies_open_and_sends_back_what_is_carried_or_dragged")
- *A pill let go on a number changes nothing, and let go on the canvas it lays its chip and
  stays:* an expression is no value, so the number takes none, and the field keeps the name.
  The pill of a call that hands a hole on lays no chip, as it is moved as a hole is
  (@edit-drop).
  #example("gui/token.rs", "a_pill_let_go_on_a_number_changes_nothing_and_on_the_canvas_lays_its_chip_and_stays")
- *A name in a field is a pill of the name, and the cross of its line takes it out.*
  #example("gui/token.rs", "a_name_in_a_field_is_a_pill_of_the_name_and_the_cross_of_its_line_takes_it_out")
- *A pill says what it names while the cursor rests on it, as Python writes it:* the
  expression as code, and a value as JSON.
  #example("gui/token.rs", "a_pill_says_what_it_names_while_the_cursor_rests_on_it_as_python_writes_it")
- *A double press on a pill lays its entry open in the sidebar, and shows the sidebar,* where
  what it names is read whole and edited. What is searched for stays.
  #example("gui/token.rs", "a_double_press_on_a_pill_lays_its_entry_open_in_the_sidebar_and_shows_the_sidebar")
- *Where a chain starts from nothing, a name of the file is picked for it,* in the pick of the
  functions, after its `@` (@gui-chain).
  #example("gui/token.rs", "where_a_chain_starts_from_nothing_a_name_of_the_file_is_picked_for_it")
- *A name where a chain starts is built on as any start is:* a call is added after it, and it
  is no pill alone. A value there stands under a literal, and is built on alike.
  #example("gui/token.rs", "a_name_where_a_chain_starts_is_built_on_as_any_start_is")
- *A value picked where a chain starts stands under a literal, as one let go there does* (@edit).
  #example("gui/token.rs", "a_value_picked_where_a_chain_starts_stands_under_a_literal_as_one_let_go_there_does")
- *Where a chain starts, every name of the file is offered but that of the entry it stands in,*
  which a drop there refuses (@edit): an entry does not name itself.
  #example("gui/token.rs", "where_a_chain_starts_every_name_of_the_file_is_offered_but_that_of_the_entry_it_stands_in")

#figure(
  image("../target/tmp/iced-gui-carry/shot-vello_cpu.png", width: 80%),
  caption: [A value carried from its chip over a field that takes it.],
)

=== The rail of a card, and a call <gui-rail>

#snip("../polaroid_gui/src/shown/card.rs", item("Socket"))
#snip("../polaroid_gui/src/card/rail.rs", item("rail"), item("makes"))

A node gives itself a hole where one of its args reads a hole and its `with` has what the
hole is given. The card of such a node has a rail over its form: a line for each
hole, with the name of the hole and what it is given, which is a slot as a field is. What it is
given on the rail is drawn as a line of the form is, by what the hole takes. The card of a group
has a rail too, with the holes that the nodes of its group leave open.

- *A card has a socket for each hole of its node, where what the hole is given is typed.* What
  the node gives and no hole reads stands last in the tone of a fault, with a cross that
  takes it out.
  #example("gui/rail.rs", "a_card_has_a_socket_for_each_hole_of_its_node_where_what_the_hole_is_given_is_typed")
- *The cross of a socket leaves its hole open.* It stands while the node gives the hole anything,
  null too. In a group, the group then has the hole, and the card of the group gives it. On the
  file's own canvas nothing gives it, which the check says.
  #example("gui/rail.rs", "the_cross_of_a_socket_leaves_its_hole_open")
- *The card of a group has a socket for each hole of its group, and one it gives nothing shows
  the default.* The default is muted and has no cross, as an arg that is left out. What is typed
  over it is what the card gives, and the default of the group stays.
  #example("gui/rail.rs", "the_card_of_a_group_has_a_socket_for_each_hole_of_its_group_and_one_it_gives_nothing_shows_the_default")
- *A part typed over in the default of a group writes that default whole,* as what the card gives,
  with the change in it.
  #example("gui/rail.rs", "a_part_typed_over_in_the_default_of_a_group_writes_that_default_whole")
- *A hole that a node in a group of the file leaves open is the group's, and its socket holds the
  default.* What is typed there is put into the `defaults` of the group and holds for every card
  that gives the hole nothing. What one card gives stands on that card. A name is not let go
  there, as a default is plain JSON.
  #example("gui/rail.rs", "a_hole_that_a_node_in_a_group_of_the_file_leaves_open_is_the_groups_and_its_socket_holds_the_default")
- *A socket is drawn as the field its hole stands in.* On the rail a number has the bounds of its
  field, and an expression is its chain. Where nothing says what a hole takes, its socket takes a
  value, and an expression let go there goes back.
  #example("gui/rail.rs", "a_socket_is_drawn_as_the_field_its_hole_stands_in")
- *A label let go on the rail of its card makes a hole, and its socket puts it back.* The
  hole stands where the field's content was, and the rail holds the content. The name of the
  hole on the rail lifts what its socket holds, and let go where the hole stands, the field
  holds it again and the hole is gone (@edit-drop).
  #example("gui/rail.rs", "a_label_let_go_on_the_rail_of_its_card_makes_a_hole_and_its_socket_puts_it_back")
- *What says that a carry would make a hole lies over the lines of its card, and moves none.*
  A card without holes has no rail, so while something is carried that would become a hole
  of it, a line that says so takes the drop in the rail's place. It lies over the top of the
  card's lines, raised as the card is, so that what is under the cursor stays there.
  #example("gui/rail.rs", "what_says_that_a_carry_would_make_a_hole_lies_over_the_lines_of_its_card_and_moves_none")

#figure(
  image("../target/tmp/iced-gui-rail/shot-vello_cpu.png", width: 80%),
  caption: [A card with a hole it gives a number, and something given that no hole reads.],
)

#snip("../polaroid_gui/src/card/form/filler.rs", item("named"), item("typed"))

- *A name that is a function is drawn with a socket for each of its holes,* in the order they
  first stand in its body. It is laid out as any call is (@gui-chain): its pill, and under it each
  socket on a line of its own after the name of its hole. Folded, it is written on its line. Each
  is a slot, so a name is carried into it as into a field, and the pill lifts the whole call. What
  is let go on the pill takes the place of the call, by what that place takes.
  #example("gui/rail.rs", "a_name_that_is_a_function_is_drawn_with_a_socket_for_each_of_its_holes")
- *What a socket of a call is given is written as its hole takes it.* A value carried where an
  expression is taken stands under a literal.
  #example("gui/rail.rs", "what_a_socket_of_a_call_is_given_is_written_as_its_hole_takes_it")
- *An argument let go on the band of its expression becomes a hole of it.* The band is the
  open entry of the expression, in the sidebar and on a chip laid open; an argument of a call
  that is laid out is lifted by the grip before it. It is veiled while the cursor is on it,
  wherever the argument was lifted. What a call gives it, let go on the hole in the band, is put
  back (@edit-drop).
  #example("gui/band.rs", "an_argument_let_go_on_the_band_of_its_expression_becomes_a_hole_of_it")
- *A part of an expression let go on itself goes back:* on its pill or its grip, on the slot it
  was lifted out of, and on its own lines where it is laid out.
  #example("gui/chain.rs", "a_part_of_an_expression_let_go_on_itself_goes_back")
- *A field of an open value is carried as the name of that part,* lifted by its grip.
  #example("gui/band.rs", "a_field_of_an_open_value_is_carried_as_the_name_of_that_part")

#figure(
  image("../target/tmp/iced-gui-call/shot-vello_cpu.png", width: 80%),
  caption: [A filter by a function, which is given the column it reads.],
)

== What lies open <gui-opened>

#snip("../polaroid_gui/src/editor/over.rs", item("Open"), item("over"))

The menu of the canvas (@gui-menu), the picker of tags (@gui-tags) and the menu of the glass
(@gui-glass) lie over the whole window, one at a time: the editor holds which one is open and for
what. A right press anywhere closes what was open, and where it was (`aim`, @iced-menu) is the point
where the next one opens.

- *A press beside what lies open closes it and does nothing else:* the selection stays, and no
  button under it is pressed.
  #example("gui/select.rs", "a_press_beside_what_lies_open_closes_it_and_does_nothing_else")
- *The picker opens at the press and at its full size, whatever the zoom.* It is moved to lie in the
  window, and scrolls where it is taller than its room.
  #example("gui/tags.rs", "the_picker_opens_at_the_press_and_at_its_full_size_whatever_the_zoom")
- *The picker stays with the card it was opened for, and closes with it.* It is open for the key of
  the card, which the card keeps when others go.
  #example("gui/select.rs", "the_picker_stays_with_the_card_it_was_opened_for_and_closes_with_it")

== Tags <gui-tags>

#snip("../polaroid_gui/src/tags.rs", item("Carrier"), item("place"), item("tags"), item("carriers"), item("all"), item("color"))

#snip("../polaroid_gui/src/tags/edit.rs", item("ticked"), item("fitted"), item("retagged"), item("repainted"))

#snip("../polaroid_gui/src/tags/state.rs", item("State"), item("Message"), item("update"))

A tag is a word that a name or a node of the file carries, for a person to find and to mark
things by. A node keeps its tags in its own `ui`, and the file keeps those of an expression,
a value or a group in its `ui` by the name, with the colour of each tag. Tags are not held
anywhere else: which tags there are is read from what carries them, so a tag is there while
something carries it and gone with the last. The colours are made to fit the tags in use after
every edit of the file that is more than a look (@gui-undo), whatever it changes, and in the same
step of undo. A tag that a file written by hand gives no colour is grey until then. A change of
tags is an edit of `ui` alone (@edit): it is undone, it leaves the file unsaved, and it asks no
check.

#snip("../polaroid_gui/src/tags/picker.rs", item("picker"))

#snip("../polaroid_gui/src/tags/dots.rs", item("dot"), item("dots"), item("tick"))

#snip("../polaroid_gui/src/card.rs", item("tagged"))

#snip("../polaroid_gui/src/shown/marks.rs", item("through"))

- *A right press on the name of an entry opens the picker of its tags, and a press beside
  closes it.* The picker (@gui-opened) is a field for a new one, and a tick for each tag in use.
  #example("gui/tags.rs", "a_right_press_on_the_name_of_an_entry_opens_the_picker_of_its_tags_and_a_press_beside_closes_it")
- *The field for a new tag keeps its place and the caret when a tag is added,* so several are typed
  one after the other: it stands over the tags, and a tag more is a line under it.
  #example("gui/tags.rs", "the_field_for_a_new_tag_keeps_its_place_and_the_caret_when_a_tag_is_added")
- *A right press on a chip opens the picker of its name,* as one on its entry does.
  #example("gui/chip.rs", "a_right_press_on_a_chip_opens_the_picker_of_its_name")
- *A press anywhere on a line of ticks ticks it:* on its box, its dot or its name, here and in the
  menu of the glass (@gui-glass). A name longer than the list is wide is cut.
  #example("gui/tags.rs", "a_press_anywhere_on_a_line_of_ticks_ticks_it")
- *The picker of tags opens with the caret in its field, and keeps it there when a tag is entered.*
  #example("gui/tags.rs", "the_picker_of_tags_opens_with_the_caret_in_its_field_and_keeps_it_there_when_a_tag_is_entered")
- *A tag new to the file takes the hue the fewest tags have,* of a palette of nine, and of
  those the first.
  #example("gui/tags.rs", "a_tag_new_to_the_file_takes_the_hue_the_fewest_tags_have")
- *A tag that nothing carries any more leaves the file with its colour.* It may be unticked, or
  what carried it deleted.
  #example("gui/tags.rs", "a_tag_that_nothing_carries_any_more_leaves_the_file_with_its_colour")
- *A tag that comes with a pasted card takes a hue as a new one does.* The clipboard holds no
  colours.
  #example("gui/tags.rs", "a_tag_that_comes_with_a_pasted_card_takes_a_hue_as_a_new_one_does")
- *A file whose colours are no object is edited all the same.* What a person wrote there stays, and
  the tags are grey.
  #example("gui/tags.rs", "a_file_whose_colours_are_no_object_is_edited_all_the_same")
- *A change of tags asks no check, leaves the file unsaved, and is undone.*
  #example("gui/tags.rs", "a_change_of_tags_asks_no_check_and_leaves_the_file_unsaved_and_is_undone")
- *A card is tagged at a right press on its plate, and keeps its tags in its own `ui`.* Each
  is a dot in the corner of the plate. A closed note has no plate, and is tagged on its sheet
  (@gui-note).
  #example("gui/tags.rs", "a_card_is_tagged_at_a_right_press_on_its_plate_and_keeps_its_tags_in_its_own_ui")
- *A card has the tags of the names its node uses,* each a hollow dot beside its own, worked
  out when what is shown is made.
  #example("gui/tags.rs", "a_card_has_the_tags_of_the_names_its_node_uses")
- *The card of a group has the tags of the nodes in it and of the names they use,* each a hollow
  dot, and so has a card whose group holds such a card, and so on outward.
  #example("gui/tags.rs", "the_card_of_a_group_has_the_tags_of_the_nodes_in_it_and_of_the_names_they_use")
- *An entry that is renamed keeps its tags:* the edit that renames it carries them.
  #example("gui/tags.rs", "an_entry_that_is_renamed_keeps_its_tags")
- *The search finds an entry by a tag it carries.*
  #example("gui/tags.rs", "the_search_finds_an_entry_by_a_tag_it_carries")

#snip("../polaroid_gui/src/tags/list.rs", item("list"))

The button beside the search lists the tags in use over what the file names, each with how
many carry it.

- *The tags of the file are listed, and one named anew is called so everywhere* it is
  carried, with its colour.
  #example("gui/tags.rs", "the_tags_of_the_file_are_listed_and_one_named_anew_is_called_so_everywhere")
- *Enter names the tag and leaves its field.* The list is in the order of the names, so another tag
  may stand in its line then. The board is given the focus, as where a menu opens.
  #example("gui/tags.rs", "enter_names_the_tag_and_leaves_its_field")
- *Two tags given one name are one.* What carried either carries it once, in the colour the name
  had.
  #example("gui/tags.rs", "two_tags_given_one_name_are_one")
- *A tag is not named as nothing.*
  #example("gui/tags.rs", "a_tag_is_not_named_as_nothing")
- *The dot of a listed tag gives it the next hue, and a tag taken off is on nothing.*
  #example("gui/tags.rs", "the_dot_of_a_listed_tag_gives_it_the_next_hue_and_a_tag_taken_off_is_on_nothing")
- *The picker of a card and the list of tags are pictured,* for the eye.
  #example("gui/tags.rs", "the_picker_of_a_card_and_the_list_of_tags_are_pictured")

== The menu of the canvas <gui-menu>

#snip("../polaroid_gui/src/canvas/menu.rs", item("Pick"), item("view"), item("picked"))
#snip("../polaroid_gui/src/catalog.rs", item("CATEGORIES"), item("category"))

A right press on the background of the canvas opens the toolkit's menu there (@iced-menu).
It lists the blocks a worker told of by the categories of the catalog, with "Other" for what
the catalog has no line for; then the groups of the file and of the plugins, each as a card
and "as a copy"; then the expressions, the functions and the values in the order the sidebar
lists them; and last the commands of the clipboard and of the selected cards that can be done
now (@gui-clipboard, @gui-select). A list that offers nothing is left out. A line of a command
tells that command, and any other stands for a `Pick`: the edit is made of it only once it is
picked, so a view makes no edit for each block. While a group is shown its ends, `input` and
`output`, come first among the groups, and no chip is offered (@gui-group). In a plugin's group it
lists commands alone.

- *A right press on the background opens the menu, and a block picked is added where it was
  opened,* under an id that is free, unwired and closed; a note is laid open (@gui-note). The pick
  closes the menu.
  #example("gui/menu.rs", "a_right_press_on_the_background_opens_the_menu_and_a_block_picked_is_added_where_it_was_opened")
- *The blocks come first, so a card that is selected leaves each at its line.* A block just added is
  selected, and the next is picked at the same line.
  #example("gui/menu.rs", "the_blocks_come_first_so_a_card_that_is_selected_leaves_each_at_its_line")
- *The menu offers each group as a card and as a copy, and each name as a chip.* The copy is
  the nodes of the group and follows no later edit of it (@edit); the chip is laid as one
  dragged from the sidebar is (@gui-carry).
  #example("gui/menu.rs", "the_menu_offers_each_group_as_a_card_and_as_a_copy_and_each_name_as_a_chip")
- *A command picked in the menu is told as its shortcut tells it,* so the log has its line too
  (@gui-log). The menu closes.
  #example("gui/menu.rs", "a_command_picked_in_the_menu_is_told_as_its_shortcut_tells_it")
- *A canvas with nothing on it says how a block is added.* A right press is no button and has no
  key, so a new file and an empty group say it in their middle until the first card or chip lies
  there. A group that a plugin brings takes none and says nothing of it.
  #example("gui/menu.rs", "a_canvas_with_nothing_on_it_says_how_a_block_is_added")
- *A press beside the menu closes it, and the menu is pictured.*
  #example("gui/menu.rs", "a_press_beside_the_menu_closes_it_and_the_menu_is_pictured")

== The selection <gui-select>

#snip("../polaroid_gui/src/editor/select.rs", item("of_selected"), item("bring"), item("pick"))
#snip("../polaroid_gui/src/canvas/put.rs", item("moved"))

The editor keeps which cards and chips are selected; the board tells it whenever a gesture
changes that, and draws a halo around each (@iced). What is gone is selected no more. The
commands of the selected cards are lines of the one table: Delete, Group and Ungroup, which the
menu lists after those of the clipboard while they can be done, and Open or close, Keep and Stop
here, which have keys alone. Of these Delete alone does something to a chip. A plain key is a
command only while no field and no table has the focus.

- *A press in the form of an open card selects the card.* A closed chip takes every press on it,
  so Shift adds it and does not let it go.
  #example("gui/select.rs", "a_press_in_the_form_of_an_open_card_selects_the_card")
- *The wheel over the lines of an open card is the card's while it is selected, and the canvas's
  else.* So is the wheel over its figure. Over its head, its edge and a table that is all in view
  the wheel is always the canvas's.
  #example("gui/select.rs", "the_wheel_over_the_lines_of_an_open_card_is_the_cards_while_it_is_selected_and_the_canvass_else")
- *The cards pressed with Shift are selected, and go along with one of them that is dragged.*
  The board tells one move, and the editor moves each selected card by it, as one edit. A card
  that is not selected goes alone. Select all selects every card and every chip.
  #example("gui/select.rs", "the_cards_pressed_with_shift_are_selected_and_go_along_with_one_of_them_that_is_dragged")
- *Group leaves one card of a new group selected, Ungroup its nodes, and Delete none.* The
  group is `group`, or `group_2` where that is taken (@edit). What an edit brings onto the
  canvas is selected in place of what was: so Ungroup undoes Group at once, and what the menu
  adds can be opened with Enter or deleted, but a note, which is open and has the focus in its text
  (@gui-note). Ungroup is taken only for one selected card of a group.
  #example("gui/select.rs", "group_leaves_one_card_of_a_new_group_selected_ungroup_its_nodes_and_delete_none")
- *What an edit brings goes a step on while its corner lies on that of a card,* or less than half
  a step from it: right and down, all that came keeping its distances. So a second paste does
  not land on the first, nor a node that comes out of a group on the card beside it. Cards may
  still overlap, and a large open one can cover a tile. What came is selected, so one drag takes
  it on.
  #snip("../polaroid_gui/src/shown/places.rs", item("aside"))
  #example("gui/select.rs", "what_an_edit_brings_goes_a_step_on_while_its_corner_lies_on_that_of_a_card")
- *The selected cards are opened, kept and stopped together, as the first of them is not:* a
  selection of one kept card and one that is not is let go, and kept at the next press.
  #example("gui/select.rs", "the_selected_cards_are_opened_kept_and_stopped_together_as_the_first_of_them_is_not")
- *The menu lists the commands of the selected cards last, with their shortcuts,* after those
  of the clipboard. A right press on a selected card opens it as one on the background does, but on
  its plate or on the sheet of a closed note, which open the picker of tags. So the commands of a
  selected note are at a right press on the background.
  #example("gui/select.rs", "the_menu_lists_the_commands_of_the_selected_cards_last_with_their_shortcuts")

== A group on the canvas <gui-group>

#snip("../polaroid_gui/src/shown/canvas.rs", item("Canvas"), item("nodes"))
#snip("../polaroid_gui/src/canvas/crumbs.rs", item("view", body: false))
#snip("../polaroid_gui/src/editor/select.rs", item("keep"))

The canvas shows one list of nodes: the file's own, or a group's. Which one is the window's own to
know, a `Canvas` (kept in `Chosen`, @gui-stacks), and all else follows from it when `Shown` is made:
the list, the cards, and the path of each node, by which the workers told of it. The inside of a
group card is the group as it stands under that card, `t/first` for the node `first` of the group
that `t` stands for; a group shown by its name alone has no path, and no worker tells of its nodes.
A check tells of every path, so a card inside is laid open as one of the file is. The chips lie
among the file's own cards alone. Each canvas has its own pan and zoom, kept while it is the one
shown or on the way out of it.

- *A double press on the card of a group shows its nodes, as they stand under that card.* The
  card of a group is laid open by its arrow, or by Enter while it is selected. An output there
  has the frame the nodes beside it read, and the frame the workers know, which for an end of the
  group is that of the card.
  #example("gui/group.rs", "a_double_press_on_the_card_of_a_group_shows_its_nodes_as_they_stand_under_that_card")
- *The plate of a group card bears the nodes of its group as they lie, and their wires.* Each
  node is a tile at its place, and each wire a line from the right side of the tile it reads
  to the left side of the one that reads it, so the icon changes as the group does.
  #example("gui/group.rs", "the_plate_of_a_group_card_bears_the_nodes_of_its_group_as_they_lie_and_their_wires")
- *The card of a group stands faulty where a node in it does, and says which.* It says
  "in `first`: …". A fault that comes in by a wire of the card is said as any card says it:
  "reads 'a/frame', which is faulty".
  #example("gui/group.rs", "the_card_of_a_group_stands_faulty_where_a_node_in_it_does_and_says_which")
- *The crumbs say the way from the file, and a step pressed, or Leave, shows what is further
  out.* They are a strip over the canvas, as tall as the bar, while a group is shown: the file
  by its name, then each card on the way with the name of its group. Leave, Alt+ArrowUp, goes
  one step out. Why the holes of the group shown cannot be told is said beside them.
  #example("gui/group.rs", "the_crumbs_say_the_way_from_the_file_and_a_step_pressed_or_leave_shows_what_is_further_out")
- *A group is shown with all its cards, and what is further out where it was left.* They are drawn no
  larger than at full size, and are shown whole each time a group is entered.
  #example("gui/group.rs", "a_group_is_shown_with_all_its_cards_and_what_is_further_out_where_it_was_left")
- *An edit inside a group changes the group, and a canvas whose card is gone shows the file:*
  the nearest canvas out of it that is left, after a delete or an ungroup.
  #example("gui/group.rs", "an_edit_inside_a_group_changes_the_group_and_a_canvas_whose_card_is_gone_shows_the_file")
- *A frame inside a group card is kept by the window alone, and a Run collects it.* The file
  cannot keep it, as the core refuses a kept frame of a node inside a group; so the tick is
  gone with the window, and it holds for the card the group was shown under. An output of the
  group is no such frame, as it is the card's own.
  #example("gui/group.rs", "a_frame_inside_a_group_card_is_kept_by_the_window_alone_and_a_run_collects_it")
- *An output of a group is the frame of its card, inside and outside alike.* So the end stands as
  the card's output does, shows the rows that a Run collected of it, and is kept in the file.
  #example("gui/group.rs", "an_output_of_a_group_is_the_frame_of_its_card_inside_and_outside_alike")
- *A frame kept inside a group card stays kept when its node or a card on the way to it is renamed.*
  The window holds it by the keys of the cards (@gui), as a kept frame of the file follows its node.
  #snip("../polaroid_gui/src/keys.rs", item("tick"))
  #example("gui/group.rs", "a_frame_kept_inside_a_group_card_stays_kept_when_its_node_or_a_card_on_the_way_to_it_is_renamed")
- *A node stopped inside a group is left out of a Run, with all that reads the card of it.*
  #example("gui/group.rs", "a_node_stopped_inside_a_group_is_left_out_of_a_run_with_all_that_reads_the_card_of_it")
- *A group no card stands for is shown from the sidebar, and no worker tells of its nodes:* a
  double press on its name shows it, its cards stand unknown, and nothing there is kept.
  #example("gui/group.rs", "a_group_no_card_stands_for_is_shown_from_the_sidebar_and_no_worker_tells_of_its_nodes")
- *Inside a group the menu offers its ends, and what is picked is added to the group.*
  #example("gui/group.rs", "inside_a_group_the_menu_offers_its_ends_and_what_is_picked_is_added_to_the_group")
- *A group a plugin brings is shown under its card, and no edit changes it:* why not is said
  at the foot. Its nodes get keys as a worker tells of the group, since no edit does.
  #example("gui/group.rs", "a_group_a_plugin_brings_is_shown_under_its_card_and_no_edit_changes_it")
- *The nodes of a group a plugin brings have places too, so ungrouped they lie where the card
  lay.* A plugin writes none, so each is given one as the worker tells of the group.
  #example("gui/group.rs", "the_nodes_of_a_group_a_plugin_brings_have_places_too_so_ungrouped_they_lie_where_the_card_lay")
- *In a plugin's group Copy is offered, and no command that changes the group.* The menu has the
  commands of the selected cards alone, and does not open while none is selected; a card has no
  arrow and no square. One that the plugin's file has open is drawn open, and a change in it is
  answered at the foot. A copy is pasted into the file, where its cards can be laid open and
  changed.
  #example("gui/group.rs", "in_a_plugins_group_copy_is_offered_and_no_command_that_changes_the_group")

== Stacks <gui-stacks>

#snip("../polaroid_gui/src/shown/stacks.rs", item("kinds"), item("stacks"))
#snip("../polaroid_gui/src/editor/stack.rs", item("stacked"), item("stack"), item("spread"))

Cards of one block and the same args that lie at the very same place are a stack, found
when `Shown` is made. A stack is one card to the board, known by the first of its cards as
the nodes stand, so what the board keeps of it stays while another card comes to the top; it
shows the card on top, and the wires of all its cards end at it. A note stacks with nothing.
Which card is on top is the window's own to know, with the canvas and the ticks, in `Chosen`.

- *A card rested on one of its kind and let go there lies on it as a stack with a badge.*
  The board asks whether the two stack while one is dragged (@iced), and the card takes the
  place, the size and the open of the other, as do the cards stacked with it already. It is
  the one on top. A card of another kind is moved there and no more.
  #example("gui/stack.rs", "a_card_rested_on_one_of_its_kind_and_let_go_there_lies_on_it_as_a_stack_with_a_badge")
- *A move, an open and an edit of the args go to every card of a stack,* as does a resize:
  every edit a person makes goes through `stacked`, which makes a put into the args, the
  place, the size or the open of a stacked card for each card of its stack, so no view knows
  of stacks, nor of defaults: `stacked` puts a default whole before the put into a part of it
  (@gui-form).
  #example("gui/stack.rs", "a_move_an_open_and_an_edit_of_the_args_go_to_every_card_of_a_stack")
- *A stop and a delete go to the card on top of a stack alone,* as do a wire, a rename, a
  tick and a tag.
  #example("gui/stack.rs", "a_stop_and_a_delete_go_to_the_card_on_top_of_a_stack_alone")
- *A press on the badge brings the next card up, and a double press lays the cards apart:*
  each a step right of and below the one before, the one on top where the stack was. The
  badge is no button, as a button would keep the second press from the area that tells it.
  #example("gui/stack.rs", "a_press_on_the_badge_brings_the_next_card_up_and_a_double_press_lays_the_cards_apart")

== Copy and paste <gui-clipboard>

#snip("../polaroid_gui/src/clipboard.rs", item("Entry"), item("Clipboard"), item("Message"), item("update"))
#snip("../polaroid_gui/src/editor/clip.rs", item("clip"), item("paste"))

A copy is the selected nodes with the expressions, values and groups they name (@edit), and
the time the clock read. It is added to the clipboard of the person, which the sidebar lists
under what the file names and above the plugins, the newest first, and which is a file of the user
directory, `clipboard.json`, beside
the word on the plugins: so what was copied in one file is pasted into another, and in
another session. The editor reads no clock and not the file of the clipboard. The program reads the
clock for a
copy and tells the editor with it, reads the file as the window opens, and writes it when
the editor returns that it changed; a copy it also hands to the system's
clipboard, as the text of a file. A file that does not read or cannot be written is said at
the foot. Copy, Cut and Paste are commands (@gui-commands), listed in the menu, each
where it can be done, so a text field keeps its own keys for them.

- *Paste adds the cards that were copied under free ids, wired among themselves, and selects
  them.* A wire among them follows the new ids. By its shortcut, their top left lies a step in
  from the corner of what the canvas shows, and a step on where a card lies there (@gui-select).
  An end of a group is left behind on the file's canvas.
  #example("gui/clipboard.rs", "paste_adds_the_cards_that_were_copied_under_free_ids_wired_among_themselves_and_selects_them")
- *Where it was copied, a card reads what its original reads, until another file is opened.* On
  that canvas it is wired to the same cards, and in that file it names the same expressions, values
  and groups. A copy knows its file as long as that is open, so in another session it is one of
  another file.
  #example("gui/clipboard.rs", "where_it_was_copied_a_card_reads_what_its_original_reads_until_another_file_is_opened")
- *Cards whose file gives them no place are pasted as far from each other as they are seen.*
  #example("gui/clipboard.rs", "cards_whose_file_gives_them_no_place_are_pasted_as_far_from_each_other_as_they_are_seen")
- *A cut takes the cards off the canvas and onto the clipboard.* What they stood between is joined
  as after Delete (@edit).
  #example("gui/clipboard.rs", "a_cut_takes_the_cards_off_the_canvas_and_onto_the_clipboard")
- *A cut leaves the selected chips where they lie.*
  #example("gui/clipboard.rs", "a_cut_leaves_the_selected_chips_where_they_lie")
- *Paste in the menu adds the cards where the menu was opened.*
  #example("gui/clipboard.rs", "paste_in_the_menu_adds_the_cards_where_the_menu_was_opened")
- *The sidebar lists what was copied, newest first, and the entry pressed is the one
  pasted:* the newest after every copy. Each entry reads its time and the ids of its nodes;
  its cross alone takes it off.
  #example("gui/clipboard.rs", "the_sidebar_lists_what_was_copied_newest_first_and_the_entry_pressed_is_pasted")
- *The copy that Paste adds is listed whatever is searched for.* The others are searched by the ids
  of their nodes.
  #example("gui/clipboard.rs", "the_copy_that_paste_adds_is_listed_whatever_is_searched_for")
- *An entry reads its first three ids and counts the rest:* `welcome, step_1, step_2 + 41`.
  #example("gui/clipboard.rs", "an_entry_reads_its_first_three_ids_and_counts_the_rest")
- *What is copied again is listed once, as the newest.*
  #example("gui/clipboard.rs", "what_is_copied_again_is_listed_once_as_the_newest")
- *The clipboard is folded onto the entry that Paste adds,* by the arrow of its head, and laid
  open by it again.
  #example("gui/clipboard.rs", "the_clipboard_is_folded_onto_the_entry_that_paste_adds")
- *The clipboard holds the newest fifty entries.* A copy beyond that lets go of the oldest, and
  so does a file that holds more as it is read.
  #example("gui/clipboard.rs", "the_clipboard_holds_the_newest_fifty_entries")
- *An entry named after a right press is kept as a group of the file.* A right press on an entry
  puts a field in its place, with the focus and a name, selected whole: what is typed takes its
  place. Enter makes a group of that name of the nodes of the entry, with the
  expressions, values and groups they name, as a paste brings them: wired as they were among
  themselves, with an input for each frame they read of another node and an output for each that
  none of them reads. The group is listed under Groups, to be laid on a canvas as a card
  (@gui-menu). The field is red while the name is empty, another's, or one the
  entry brings itself, and Enter keeps nothing then; leaving the field keeps nothing either. The
  entry stays on the clipboard, and the edit is undone as any other. So the clipboard is what was
  copied of late, and what is worth keeping is given a name.
  #example("gui/clipboard.rs", "an_entry_named_after_a_right_press_is_kept_as_a_group_of_the_file", "what_is_typed_after_a_right_press_on_an_entry_takes_the_place_of_the_name_proposed")
- *The name proposed for an entry is none that the entry brings,* and none that the file has:
  `group_2` for an entry with a card of a group `group`.
  #example("gui/clipboard.rs", "the_name_proposed_for_an_entry_is_none_that_the_entry_brings")
- *What was copied in one file is pasted into another.* A card there that has the id a pasted
  card read is another card, so the pasted one is not wired to it.
  #example("gui/clipboard.rs", "what_was_copied_in_one_file_is_pasted_into_another", "a_card_pasted_into_another_file_is_not_wired_to_the_card_there_of_the_id_it_read")
- *The clipboard is written to a file of the user directory and read from it again.*
  #example("gui/clipboard.rs", "the_clipboard_is_written_to_a_file_of_the_user_directory_and_read_from_it_again")
- *A copy is handed to the system's clipboard as the text of a file that Load reads,* with the
  Polars and the directory of the file it was copied from. A wire to a card that was not copied is
  in it as it stood, and leads nowhere there. An end of a group that was copied is in it too.
  #example("gui/clipboard.rs", "a_copy_is_handed_to_the_systems_clipboard_as_the_text_of_a_file_that_load_reads")

== The gallery <gui-gallery>

#snip("../polaroid_gui/src/catalog.rs", item("pictures"))
#snip("../polaroid_gui/src/picture.rs", item("Picture"))
#snip("../polaroid_gui/src/shown/gallery.rs", item("Gallery"))
#snip("../polaroid_gui/src/card/gallery.rs", item("Message"))
#snip("../polaroid_gui/src/editor/gallery.rs", item("gallery"), item("steps"), item("step"), item("pictures"))
#snip("../polaroid_gui/src/shown/gallery.rs", item("Pointed"), item("said"))
#snip("../polaroid_gui/src/card/gallery/figure.rs", item("figure"))
#snip("../polaroid_gui/src/editor/zoom.rs", item("zoom"), item("panel"), item("turned"))

The card of a plot, laid open, shows a gallery where another card shows its table: the figure
of one row of its frame, which has a figure in each row (@plot). Which blocks have a gallery,
and over which column, is one function of the catalog, so a block that draws gets one by a
line there. The frame of such a block is always asked without that column, in a Run and in
Live, and with what Live asks each kept plot is asked too, so no row is drawn that is not
shown (@run). The gallery then asks the runner for the figure of the row it shows (@work),
one at a time, and holds each with the bytes it came as. A figure is a PNG, read once as it
comes, or an SVG. Its room is as wide as the card and as
tall as leaves the lines of the card three lines to scroll in over it, so it stays in view
while the form is changed, and the runner is asked to draw it as large as that room: the
`width` and the `height` of a plot are for what a Run writes, and in a window a figure is
drawn for its card, so its text is as large in a small card as in a large one. In less room
than `FIGURE` it is drawn for that and shown smaller. Which row a gallery shows, and whether it plays, is the
window's own and in no file.

- *A plot is collected without its pictures, and its gallery shows the figure of the first
  row.*
  #example("gui/gallery.rs", "a_plot_is_collected_without_its_pictures_and_its_gallery_shows_the_figure_of_the_first_row")
- *A gallery without a figure says why:* that its plot is not kept, which stop leaves it out, that
  its rows could not be made, that no rows reach it, or that a Run gives them. While its first
  figure is on its way it says that it is being drawn.
  #example("gui/gallery.rs", "a_gallery_without_a_figure_says_why")
- *A gallery without a figure is one line, and the form has its room.* So a new plot shows its
  layers and more of what is under them. The figure takes its room once there is a row to draw.
  #example("gui/gallery.rs", "a_gallery_without_a_figure_is_one_line_and_the_form_has_its_room")
- *The slider shows another row, and a row that cannot be drawn says why in the figure's
  place,* while its neighbours draw. A figure that is held is not asked for again, and one
  that is on its way is asked for once.
  #example("gui/gallery.rs", "the_slider_of_a_gallery_shows_another_row_and_one_that_cannot_be_drawn_says_why")
- *The newest figure held stands in the place of one that is on its way,* faded but in Live, so a
  step of the slider or of Play changes the figure and nothing else. The place keeps its height
  whatever stands in it: a figure, that it is being drawn, or why it cannot be. A reason that is
  longer than the place has the room it needs.
  #example("gui/gallery.rs", "the_newest_figure_held_stands_in_the_place_of_one_that_is_on_its_way")
- *A gallery asks for one figure at a time, and passes over the rows between.* While a figure is
  on its way the slider goes on and nothing more is asked; when it came, the row shown by then
  is asked.
  #example("gui/gallery.rs", "a_gallery_asks_for_one_figure_at_a_time_and_passes_over_the_rows_between")
- *The window holds the newest sixteen figures of each plot.* So a plot that plays takes no figure
  from another, on its card or on its tile.
  #example("gui/gallery.rs", "the_window_holds_the_newest_sixteen_figures_of_each_plot")
- *A press on a gallery is its own, so its slider is dragged and its card is not.* A card is
  dragged by all of it that takes no press, and beside a thin slider that was the card. The
  slider is as tall as a small button, and shows the hand that points and not the one that
  grabs, which on the canvas is the pointer of a card that is dragged (@iced).
  #example("gui/gallery.rs", "a_press_on_a_gallery_is_its_own_so_its_slider_is_dragged_and_its_card_is_not")
- *A figure of an older file is shown faded until the next Run draws it anew,* as the rows of
  a table are: in Manual nothing a gallery shows changes before Run.
  #example("gui/gallery.rs", "a_figure_of_an_older_file_is_shown_faded_until_the_next_run_draws_it_anew")
- *In Live the figure held is not faded while the next is on its way,* and it stays in its
  place until the next came, so a value that is dragged changes the figure and nothing else.
  #example("gui/gallery.rs", "in_live_the_figure_held_is_not_faded_while_the_next_is_on_its_way")
- *In Live the figure below a stop is faded once it is old,* as the rows of a table are: no next
  one is on its way.
  #example("gui/gallery.rs", "in_live_the_figure_below_a_stop_is_faded_once_it_is_old")
- *The pixels of a picture are loaded into the window before the editor is told of it.* iced
  loads the pixels of a large picture on a thread of its own and draws nothing in their place
  until it has them, so a picture that was told at once left its place empty for a frame or
  more, and the ground showed between each figure and the next. The program asks iced for the
  pixels first and tells the editor of the picture with what keeps them loaded, which is held
  as long as the picture is. An SVG, and a row that cannot be drawn, are told as they come. No
  test pins this: the simulator runs no task of the program.

#snip("../polaroid_gui/src/run/figure.rs", item("loading"))
#snip("../polaroid_gui/src/told.rs", item("draw"))

- *A gallery that plays steps once the figure shown came, and from the last row to the
  first.* The editor says which gallery waits at which row; the program waits `PACE` and
  tells it, and a wait that was begun for another row changes nothing. So Play never runs
  ahead of the runner.
  #example("gui/gallery.rs", "a_gallery_that_plays_steps_once_the_figure_shown_came_and_from_the_last_row_to_the_first")
- *A figure is drawn for the room its card has, and anew once the card is resized.* No
  collect is asked for that: the rows are held, and the one picture is drawn again.
  #example("gui/gallery.rs", "a_figure_is_drawn_for_the_room_its_card_has_and_anew_once_the_card_is_resized")
- *The figure shown is saved as the bytes that came, under the id and the row of its node:*
  as large as its card shows it, where a Run writes it as large as its args say. The program asks the system's dialog where, and what could not be
  written is said at the foot.
  #example("gui/gallery.rs", "the_figure_shown_is_saved_as_the_bytes_that_came_under_the_id_and_the_row_of_its_node")
- *A figure is paper, and in the dark scheme it has a thin outline.* Its colours are those its plot
  says, in both schemes, so what is shown is what is saved.
  #example("gui/gallery.rs", "a_figure_is_paper_and_in_the_dark_scheme_it_has_a_thin_outline")
- *The newest figure held of a plot lies on its plate, also once the card is a tile.*
  #example("gui/gallery.rs", "the_newest_figure_held_of_a_plot_lies_on_its_plate_also_once_the_card_is_a_tile")

The figure is a still picture, and the window draws nothing of it: a person zooms and moves
it by the gallery asking the runner for the picture again in another view (@work). A view is
the part of each axis that is shown, where the whole figure's axis runs from 0 to 1, so the
editor reckons in parts alone and knows no scale. With each picture comes where the plot area
of each panel is and where each point is, with what the point says; by the areas the editor
knows where the cursor is along each axis, and by the points what it is on. Which part a
gallery shows and where the cursor is are the window's own and in no file, and a part holds
for every row of the gallery, so Play and the slider go through the rows in it.

- *A wheel over the figure asks for less of it about the cursor, once the last picture
  came.* The card is selected then. A line of the wheel leaves 0.85 of an axis, and what is under
  the cursor stays under it. While a picture is on its way the view goes on changing and nothing
  more is asked; when it came, the view that is shown by then is asked once. Show all, which the
  foot has while a part is shown, and a double press on the figure show all of it again.
  #example("gui/zoom.rs", "a_wheel_over_the_figure_asks_for_less_of_it_about_the_cursor_once_the_last_picture_came")
- *A drag moves the figure with the cursor, along the axes it was held on.* In the plot area
  the cursor is on both axes; under it or beside it, where the ticks are, on the one axis
  alone, for the wheel as for a drag. An axis that did not change is left to the plot's own
  fit. The cursor lets go where it leaves the figure. Among several panels the gesture is
  reckoned in the nearest, and every panel shows the same part.
  #example("gui/zoom.rs", "a_drag_moves_the_figure_with_the_cursor_along_the_axes_it_was_held_on")
- *The point nearest the cursor is said under the figure, and none far from all:* one line,
  within 0.03 of the picture's width, found among the points that came with the picture each
  time the cursor moves. The point said is ringed.
  #example("gui/zoom.rs", "the_point_nearest_the_cursor_is_said_under_the_figure_and_none_far_from_all")

== A note <gui-note>

#snip("../polaroid_gui/src/catalog.rs", item("is_sheet"))
#snip("../polaroid_gui/src/sheet.rs", item("Sheets"), item("markup"), item("set"))
#snip("../polaroid_gui/src/shown/sheet.rs", item("Sheet"))
#snip("../polaroid_gui/src/editor/sheet.rs", item("sets"))
#snip("../polaroid_gui/src/run/sheet.rs", item("set"))

A note that lies closed is no tile: it is its Typst, set as a sheet, with no plate, no id
and no controls, as wide as its `width` says and as tall as the text makes it. The catalog
says which block is shown so. A double press lays it open, as any card, and laid open it is
a card with its form, where the text and the width are changed; its arrow or a double press
closes it again. Typst is slow, so no sheet is set while the window is drawn: the editor
returns which sheets it shows and does not hold, those of open notes among them, each by the
Typst it is set of, which is the note's text after its width and the colours of the scheme; the
program sets
each on a thread of its own and tells the editor, which holds a sheet for as long as it is shown.
A sheet is an SVG of outlines, drawn as a figure is (@gui-gallery).

- *A note is added laid open, with the focus in its text,* so what is typed next is what it says.
  The editor returns which field is to have the focus, and the program gives it (@gui-head).
  #example("gui/note.rs", "a_note_is_added_laid_open_with_the_focus_in_its_text")
- *A note that lies closed is its Typst, set once as a sheet as tall as that makes it;* until
  it is set, it is as tall as a tile and empty.
  #example("gui/note.rs", "a_note_that_lies_closed_is_its_typst_set_once_as_a_sheet_as_tall_as_that_makes_it")
- *A word too long for a line of a note is broken where the line ends:* a path, a link, the name of
  a file or of a column. A word that fits on a line goes to the next one whole. A word of fewer than
  ten characters is not broken, nor is a formula on a line of its own, and one that is wider than
  its room is cut at the edge of the note.
  #example("gui/note.rs", "a_word_too_long_for_a_line_of_a_note_is_broken_where_the_line_ends")
- *A note whose Typst is refused is faulty, and says the line and the column:* "line 2, column 10:
  unclosed delimiter". Closed, it says so on its sheet; laid open, under the field of its text,
  while it is typed. A Run does not ask: no worker reads the Typst of a note.
  #example("gui/note.rs", "a_note_whose_typst_is_refused_is_faulty_and_says_the_line_and_the_column")
- *A note that a step back brings with its file is set again,* as nothing told of a file outlives
  it.
  #example("gui/note.rs", "a_note_that_a_step_back_brings_with_its_file_is_set_again")
- *A note that lies closed is tagged at a right press on its sheet, and shows a dot for each tag* in
  the corner of the sheet.
  #example("gui/note.rs", "a_note_that_lies_closed_is_tagged_at_a_right_press_on_its_sheet_and_shows_a_dot_for_each_tag")
- *A note laid open is a card with its form, and closed again the sheet that was set,* which is held
  while the note lies open.
  #example("gui/note.rs", "a_note_laid_open_is_a_card_with_its_form_and_closed_again_the_sheet_that_was_set")
- *A sheet is set again in the colours of the other scheme.*
  #example("gui/note.rs", "a_sheet_is_set_again_in_the_colours_of_the_other_scheme")
- *A note loads no file, and says so.* An image beside the pipeline cannot be shown in it.
  #example("gui/note.rs", "a_note_loads_no_file_and_says_so")

== The glass <gui-glass>

#snip("../polaroid_gui/src/glass/mark.rs", item("Role"), item("Mark"), item("line"), item("is_on"), item("listed"))

#snip("../polaroid_gui/src/glass.rs", item("State"), item("Message"), item("update"), item("rename"), item("follow"), item("rings"), item("view"), item("menu"))

The glass is the round button in the lower right corner of the window, as tall as a pill of
the bar. It finds cards by what they bear: a tag, or what they are to a Run. A mark that is ticked draws a ring in its colour around every card that bears
it, as wide as the ring of a status and a little outside it, so the two are read together. What is
ticked is the window's own and is not
kept in the file. The category of a block is no mark: it says nothing that the name of the
block on its card does not.

- *The glass lists the tags of the file, and after a line what a node is to a Run:* Source,
  Sink, Keep and Stop. The tags are a person's own and the rest is not, so a line parts them.
  #example("gui/glass.rs", "the_glass_lists_the_tags_of_the_file_and_after_a_line_what_a_node_is_to_a_run")
- *A ticked tag rings the card that carries it, and the one that uses a name that does.* The
  card of a group is ringed where a node in it is.
  #example("gui/glass.rs", "a_ticked_tag_rings_the_card_that_carries_it_and_the_one_that_uses_a_name_that_does")
- *A ticked role rings what is kept, or stopped, or reads no frame, or writes.* Kept is magenta,
  stopped slate, a source indigo and a sink ochre, and these are not picked. Whether a node writes
  is what the newest check found.
  #example("gui/glass.rs", "a_ticked_role_rings_what_is_kept_or_stopped_or_reads_no_frame_or_writes")
- *No role has the hue of a tag.* Nor has one the green or the red that a card is ringed in as its
  node stands.
  #example("gui/glass.rs", "no_role_has_the_hue_of_a_tag")
- *A mark ticked again rings nothing any more.*
  #example("gui/glass.rs", "a_mark_ticked_again_rings_nothing_any_more")
- *A tag named anew keeps its tick.* Where it is one with another tag then, that one is ticked.
  #example("gui/glass.rs", "a_tag_named_anew_keeps_its_tick")
- *A tag that is gone and comes again is not ticked.* A tick goes with its tag, and an undo that
  brings the tag back does not bring the tick.
  #example("gui/glass.rs", "a_tag_that_is_gone_and_comes_again_is_not_ticked")
- *The glass is lit while a mark is ticked, and its menu opens at a press and closes beside.*
  #example("gui/glass.rs", "the_glass_is_lit_while_a_mark_is_ticked_and_its_menu_opens_at_a_press_and_closes_beside")
- *The menu of the glass lies over its button, and as far from the edge of the window.*
  #example("gui/glass.rs", "the_menu_of_the_glass_lies_over_its_button_and_as_far_from_the_edge_of_the_window")
- *The glass and the rings of its marks are pictured,* for the eye.
  #example("gui/glass.rs", "the_glass_and_the_rings_of_its_marks_are_pictured")

== Plugins <gui-plugins>

#snip("../polaroid_gui/src/sidebar/plugins.rs", item("view"))
#snip("../polaroid_gui/src/sidebar/plugins/entry.rs", item("entry"))

Below what the file names, the sidebar lists the plugins a worker found for the file, the
same facts `polaroid plugins` prints. A plugin is an entry as a name of the file is: an
arrow, its name, and the button of a person's word on it. A plugin of the user's own
directory or of the program's loads by itself. One beside the file waits for a person's
word, which is "load"; a loaded one has "unload" and a refused one "forget", which take that
word back.

- *The plugins found are listed below the rest, each with how it stands and how much it
  brings:* "loaded" and how many functions and groups it brings, or why it is refused. One
  that waits is not opened, so its line has its groups alone, and that its functions are read
  once it is loaded. What was found that is no plugin is said under them.
  #example("gui/plugins.rs", "the_plugins_found_are_listed_below_the_rest_each_with_how_it_stands_and_how_much_it_brings")
- *A plugin laid open shows each function and group it brings.* A function is a kernel, by
  the name an expression calls it by: it is picked where an expression begins, among the
  functions of Polars.
  #example("gui/plugins.rs", "a_plugin_laid_open_shows_each_function_and_group_it_brings")
- *A plugin is laid open and closed by its arrow and by a double press on its name.* The file
  keeps that it lies open as it does for a name of its own (@gui-entry), under the name of the
  plugin with a dot. The key stays while the plugin is gone.
  #example("gui/plugins.rs", "a_plugin_is_laid_open_and_closed_by_its_arrow_and_by_a_double_press_on_its_name")
- *A double press on a function of a plugin lays the plugin open in the sidebar,* where its
  button is, if it waits for a person's word.
  #example("gui/plugins.rs", "a_double_press_on_a_function_of_a_plugin_lays_the_plugin_open_in_the_sidebar")
- *The search finds a plugin by what it brings,* as well as by its name.
  #example("gui/plugins.rs", "the_search_finds_a_plugin_by_what_it_brings")
- *"look again" has a new worker find the plugins, and what was run stays unless they changed.*
  The window adds and removes no plugin and names no directory: how a plugin is added and removed
  is told with the plugins directories (@trust), and a person who did so has the window look
  again, as a word on a plugin does. What failed is let go of, so that the next Run asks it again.
  Where the plugins changed, the runner is ended, as it holds what others made, the mode becomes
  Manual, and the foot says so.
  #example("gui/plugins.rs", "look_again_has_a_new_worker_find_the_plugins_and_what_was_run_stays_unless_they_changed")
- *A plugin that waits has "load", one loaded beside the file has "unload", and one refused
  after a word has "forget".* No other has a button. The press tells the editor the library
  and the word.
  #example("gui/plugins.rs", "a_plugin_that_waits_has_load_one_loaded_beside_the_file_has_unload_and_one_refused_after_a_word_has_forget")

The editor writes no permission and runs no plugin code. It returns the word, and the program
writes it into the person's directory with `polaroid_trust` and tells the editor how that went.

#snip("../polaroid_gui/src/editor/file.rs", item("reopen"))

- *A word on a plugin that was written opens the file anew in a new worker, and checks it.*
  A library once loaded stays in a process until it ends, so the checker is started again at once,
  and the runner once the plugins are found to be others.
  #example("gui/plugins.rs", "a_word_on_a_plugin_that_was_written_opens_the_file_anew_in_a_new_worker_and_checks_it")
- *A plugin that is unloaded is no longer allowed for the window alone,* where `--allow`
  named it as the window was opened.
  #example("gui/plugins.rs", "a_plugin_that_is_unloaded_is_no_longer_allowed_for_the_window_alone")
- *A word on a plugin that could not be written is said, and opens nothing.*
  #example("gui/plugins.rs", "a_word_on_a_plugin_that_could_not_be_written_is_said_and_opens_nothing")
- *A word on a plugin is a line of the log.*
  #example("gui/plugins.rs", "a_word_on_a_plugin_is_a_line_of_the_log")
- *The plugins of the sidebar are pictured,* for the eye.
  #example("gui/plugins.rs", "the_plugins_of_the_sidebar_are_pictured")

== The log <gui-log>

#snip("../polaroid_gui/src/log.rs", item("Log"), item("write"), item("opened"))

#snip("../polaroid_gui/src/log/line.rs", item("told", body: false), item("asked", body: false))

A session of the editor with one file has a log: one file
in `.polaroid_run/logs` of the output directory, named after the time the session began,
with a line for each command, question and answer, and before each line the seconds since
the session began. A Run is read in it from its command to its question and to each frame
its answer gave, between whatever came before and after. Another file that is opened is
another session.

- *A log waits until a Run has made the output directory, and is written whole then.* Looking
  at a file makes no directory: the lines wait, and they are written once the output
  directory is polaroid's (@run), at once where an earlier Run made it so. A file with no
  place has no output directory, so its lines wait for its first Save and Run.
  #example("gui/log.rs", "a_log_waits_until_a_run_has_made_the_output_directory_and_is_written_whole_then")
- *The newest ten logs of an output directory are kept.* The names are times, so the oldest
  are the first by name, and they are removed as a log is opened.
  #example("gui/log.rs", "the_newest_ten_logs_of_an_output_directory_are_kept")
- *Lines that find no place are let go of, but the newest thousand.*
  #example("gui/log.rs", "lines_that_find_no_place_are_let_go_of_but_the_newest_thousand")
- *The output directory is the one the file names, beside itself.*
  #snip("../polaroid_gui/src/editor/file.rs", item("output"))
  #example("gui/log.rs", "the_output_directory_is_the_one_the_file_names_beside_itself")
- *A command, a mode and a file are each a line, and what else a person does is none.* An
  edit is not a line of its own: the check it leads to is.
  #example("gui/log.rs", "a_command_a_mode_and_a_file_are_each_a_line_and_what_else_a_person_does_is_none")
- *A question is a line that names what is asked, and holds none of the file.*
  #example("gui/log.rs", "a_question_is_a_line_that_names_what_is_asked_and_holds_none_of_the_file")
- *A check is logged with its count of nodes,* and each fault of the file follows on a line
  of its own.
  #example("gui/log.rs", "a_check_is_logged_with_its_count_of_nodes")
- *A Run is logged from its question to each frame it gave, and no row of it.* The question
  names the frames and the writers, and the answer each frame with its count of rows or its
  fault, and why the writers did not write if they did not. The log holds names, counts,
  sizes and faults, and never data.
  #example("gui/log.rs", "a_run_is_logged_from_its_question_to_each_frame_it_gave_and_no_row_of_it")

== The demo <gui-demo>

`demo/fan_hall.json` is a tour in eleven notes: a note says what to press and what comes of it.
The tests here do what a note says, in a window that has no screen (`gui/window.rs`). Each test
first reads in the note the words it plays, so a note that says another thing fails its test.

- *In the demo, F1 turns Help on, as the welcome says.*
  #example("gui/demo.rs", "in_the_demo_f1_turns_help_on_as_the_welcome_says")
- *In the demo, a double press on `raw` leads inside and Alt with the arrow up leads out, as
  note 3 says.*
  #example("gui/demo.rs", "in_the_demo_a_double_press_on_raw_leads_inside_and_alt_with_the_arrow_up_leads_out_as_note_3_says")
- *In the demo, Names hides the sidebar and shows it again, as note 2 says.*
  #example("gui/demo.rs", "in_the_demo_names_hides_the_sidebar_and_shows_it_again_as_note_2_says")
- *Ctrl+Enter runs the demo, as its first note says.*
  #example("gui/demo.rs", "ctrl_enter_runs_the_demo_as_its_first_note_says")

== The program <gui-program>

#snip("../polaroid_gui/src/run.rs", item("Event"), item("Window"), item("run"), item("update"))

#snip("../polaroid_gui/src/run/deed.rs", item("does"))

#snip("../polaroid_gui/src/run.rs", item("backend"), item("has_gpu"))

#snip("../polaroid_gui/src/run/note.rs", item("begun"))

#snip("../polaroid_gui/src/run/workers.rs", item("start"), item("fill"), item("hand"), item("told"))

#snip("../polaroid_gui/src/run/listen.rs", item("waiting"), item("pressed"), item("waited"))

`run` is the program around the editor, and all of the window that is not tested by a
simulator: it starts the two workers, hands each what the editor asks of it, hands the editor what
they answer, and opens the system's dialogs for a file to load and for where to save. It does what
the editor returns, in its order. A worker is
this very program started again (@work), kept beside the editor so that it ends with the window.
The first checks and the second runs, and the file is opened in each as it is started, and again in
a second one that stays while the file is opened anew. Their answers are read on threads of their
own and come to the window as events. Stop, Clear and plugins that changed end the second worker and
start another in its place. Another file ends both. A file that is opened anew ends the first, and
the second too where it holds nothing of the file. A check that is asked while another is out ends
the first worker, since Polars lists a folder to its end, and a new one in its place answers it. A
worker that is lost ends both, and the next question starts two new ones.
Each worker has a number, and what comes from a worker that is no longer kept is dropped, so an answer on
its way from an ended worker never reaches the next file.
Delay's wait is a subscription that sleeps on a thread of its own, begun again for each file waited
for. The program gives the focus to what the editor names, and selects it whole. The
keys are heard in the window itself (@gui-commands), and so under a simulator. A press of a button
of the mouse, or of a key after which something else is typed, is told to the editor whichever
widget took it, since it ends a step of undo (@gui-undo). The program reads the clock, which no other part of the window does: it names the log
of a session (@gui-log) and says when each line of it is written, says when a copy was made
(@gui-clipboard), and tells the editor how long the window has been open (@gui-modes). The program
asks the editor for the title of the window (@gui-files).
On Windows the window draws with DirectX 12, since an old driver makes Vulkan flicker there, and
on macOS with what iced picks. The variable `ICED_BACKEND` names another renderer, and
`WGPU_BACKEND` another graphics API where the window does not draw in software, as for any program
of iced.
The command line starts it as `polaroid gui [<file>]`, or as `polaroid` alone (@cli). With no
file the window opens on a new file with no place, which its first Save names; with a file that is
not there yet, on a new file that its first Save writes there.

- *A worker that is lost is said at the foot of the window, and the cards stay.* A worker is
  lost where it cannot be started, where an answer of it does not read, and where its answers
  end; each is told as the reason in place of an answer.
  #example("gui/editor.rs", "a_worker_that_is_lost_is_said_at_the_foot_of_the_window_and_the_cards_stay")
- *What was run is let go of with a worker that is lost, and the foot says so.* The one
  lost may be the runner, so the mode becomes Manual and the bar offers Run, as when a Run is
  stopped. The line goes as a worker answers, or with the press that asks anew.
  #example("gui/editor.rs", "what_was_run_is_let_go_of_with_a_worker_that_is_lost_and_the_foot_says_so")
- *A press on Check asks anew for a check that went with a worker that is lost.* Nothing is asked by
  itself after a loss, as a program that cannot be started would be started without end. The
  press takes the loss from the foot, and a second press asks nothing beside the check that is out.
  #example("gui/editor.rs", "a_press_on_check_asks_anew_for_a_check_that_went_with_a_worker_that_is_lost")
- *The window never draws with OpenGL,* since wgpu loses the small icons there: the program is built
  without it. On Linux the window draws with Vulkan if a graphics card has a driver for it, and in
  software if none has, or if Vulkan cannot open it. A driver for the processor alone does not
  count, since iced's software is much faster.
  #example("gui/backend.rs", "the_window_never_draws_with_opengl")
