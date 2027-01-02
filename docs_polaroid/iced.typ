// The chapter of the toolkit: the window's theme and its widgets, which know of iced alone.
#import "figures.typ": *

= The toolkit <iced>

The crate `polaroid_iced` is what the window is drawn with: a theme, and widgets that know of
iced and of nothing else. No type of a pipeline, a document or a worker is named in it, so a
widget is tested by what it draws and tells, with no file behind it. The faces of
its text are Zink's, so a window and the pictures in it are set alike.

== The theme

#snip("../polaroid_iced/src/theme.rs", item("light", body: false), item("dark", body: false), item("settings", body: false))

Every colour, size and space of the window's look is named once, in `theme`, and a widget reads
it there. What a widget measures of a gesture, as the six pixels of a step of `scrub`, and the
strokes a sign is drawn of, are its own. The colours are the
roles of Material Design 3 in its baseline schemes, with two roles more, for what succeeded and
for what warns.

#snip("../polaroid_iced/src/theme/scheme.rs", item("Role"), item("Scheme"))

- *A theme gives its scheme back.* A style is a function of iced's `Theme`, and reads the scheme
  it is drawn in from it; iced's own styles are drawn in the same roles, through the palette the
  scheme gives.
  #example("iced/theme.rs", "a_theme_gives_its_scheme_back")
- *Every role reads on its colour and on its container.* The contrast is WCAG's, and 4.5 is what
  it asks of text.
  #example("iced/theme.rs", "every_role_reads_on_its_colour_and_on_its_container")
- *Text reads on every surface: plain, quiet, as a warning and as an error.* So does a tooltip on
  its own ground, and a placeholder in the well of a field.
  #example("iced/theme.rs", "text_reads_on_every_surface_plain_quiet_warning_and_in_error")
- *A layer over a colour mixes them by its opacity.* A hover, a press, a tint and a veil are all
  one colour laid over another, by the opacities of `theme::opacity`.
  #snip("../polaroid_iced/src/theme/color.rs", item("over", body: false), item("contrast", body: false))
  #example("iced/theme.rs", "a_layer_over_a_colour_mixes_them_by_its_opacity")
- *Text is set in the faces of the plots, on lines of whole pixels.* `settings` loads the faces
  and is what a window and a simulator of it are started with, so a test measures text as the
  window draws it. A size is made from the height of its line, so like rows lie a whole number of
  pixels apart, and each is drawn as crisp as the next.
  #snip("../polaroid_iced/src/theme/scale.rs", item("size"), item("line"), item("DESCENT"))
  #example("iced/theme.rs", "text_is_set_in_the_faces_of_the_plots_on_lines_of_whole_pixels")
- *A card is filled a step above the window and outlined quietly.* How high a surface lies is an
  `Elevation`: the container it is filled with and the shadow it casts.
  #snip("../polaroid_iced/src/theme/elevation.rs", item("Elevation"))
  #example("iced/theme.rs", "a_card_is_filled_a_step_above_the_window_and_outlined_quietly")

== The board

#snip("../polaroid_iced/src/board/card.rs", item("card", body: false))
#snip("../polaroid_iced/src/board.rs", item("board", body: false))
#snip("../polaroid_iced/src/board/tell.rs", item("Told"))

The board is the canvas the cards of a pipeline lie on: cards with a key, a place and a size,
drawn in order, panned and zoomed. It is given each card as plain data and one function that
builds the content of a card from its key, and it calls that function for the cards in view
alone. What costs is then what is seen and not what the file holds: a file of five thousand
nodes builds the two dozen cards of its window.

What a gesture came to is told through one function, which makes a message of it or none. A window
hears of what it makes a message of.

#snip("../polaroid_iced/src/board/state.rs", item("State"), item("Gesture"))

*A gesture is the board's own,* kept in iced's widget tree as a scroll position is a
scrollable's, so it outlives the view being built again. The window gives each card's place as
the file has it, and the view to show them from. While a card or the view is dragged the board
draws it at that place and the drag, and tells the drag at its release. The window never holds a
copy of a drag, and the board none of a place or a view.

- *Only the cards in view are built, and one more when a pan brings it in.* A place is known
  before anything is laid out, so what is in view is found by comparing rectangles. A pan that
  brings no card in and takes none out builds nothing; one that does builds the cards in view
  again.
  #example("iced/board.rs", "only_the_cards_in_view_are_built_and_one_more_when_a_pan_brings_it_in")
- *A card dragged is told once at its release, how far.* The pointer is an open hand over
  all of a card that takes no press of its own. How far is a distance among the cards, whatever the
  zoom; the window adds it to the place of every card that goes along.
  #example("iced/board.rs", "a_card_dragged_is_told_once_at_its_release_how_far")
- *A press let go where it was made moves nothing.*
  #example("iced/board.rs", "a_press_let_go_where_it_was_made_moves_nothing")
- *A card pressed twice in a row on what it holds is told, and drags nothing.* What the card
  holds sees the press first, so a second press on a button of it is the button's. The window
  lays a tile open so (@gui).
  #example("iced/board.rs", "a_card_pressed_twice_in_a_row_on_what_it_holds_is_told_and_drags_nothing")
- *A drag goes on through a view built in its middle.* An answer of a worker has the window
  build its view while a card is held; the card stays under the cursor and is told as if nothing
  had come.
  #example("iced/board.rs", "a_drag_goes_on_through_a_view_built_in_its_middle")
- *What is dragged stays under the cursor while the wheel pans or zooms,* so a card is brought to a
  place that was out of view when it was pressed. A gesture is measured among the cards, from where
  it was begun there.
  #snip("../polaroid_iced/src/board/gesture.rs", item("lead"))
  #example("iced/board.rs", "what_is_dragged_stays_under_the_cursor_while_the_wheel_pans_or_zooms")
- *Escape, and the window left, end a drag with nothing changed.* The gesture is dropped as a press
  drops one that lost its release, and the release that follows tells nothing.
  #example("iced/board.rs", "escape_and_the_window_left_end_a_drag_with_nothing_changed")
- *A press that a card takes drags nothing.* A press selects and raises its card first, but on a
  port. Then the card's own widgets see it, and the board makes a drag or a pan only of a press
  that none of them took.
  #example("iced/board.rs", "a_press_that_a_card_takes_drags_nothing")
- *A card keeps its state when one before it goes.* The state of a card, such as the field that
  is typed in, is kept by its key, and stays while the card is out of view. The states of the
  cards in view are the children of the board in iced's widget tree, in the order drawn, so a
  frame looks no card up by its key.
  #example("iced/board.rs", "a_card_keeps_its_state_when_one_before_it_goes")
- *Only the top card under the cursor takes a press.* The others see a cursor that something
  lies over.
  #example("iced/board.rs", "only_the_top_card_under_the_cursor_takes_a_press")
- *The button let go is told with where on the board it was and the card there, and off the
  board without.* A window that lets something go on the board hears of it: the board alone knows
  which card lies on top where. It is told last, after what the cards hold, and outside the window
  too, so a window learns from it that a hand is empty.
  #example("iced/board.rs", "the_button_let_go_is_told_with_where_on_the_board_it_was_and_the_card_there_and_off_the_board_without")
- *A card that is pressed comes to the top and stays there.* The order is the board's own too:
  later cards lie over earlier ones, a new card over all that were there, and a pressed one over
  all.
  #example("iced/board.rs", "a_card_that_is_pressed_comes_to_the_top_and_stays_there")
- *The wheel zooms about the cursor, and pans while Ctrl is held,* across with Shift too.
  #snip("../polaroid_iced/src/board/view.rs", item("View"), item("at", body: false))
  #example("iced/board.rs", "the_wheel_zooms_about_the_cursor_and_pans_while_ctrl_is_held")
- *The wheel over a selected card is the card's first.* What the card does not take zooms, as it
  does over every other card.
  #example("iced/board.rs", "the_wheel_over_a_selected_card_is_the_cards_first")
- *A board shows its cards from the view it is given.* A drag of the view that no one is told of
  is gone once the window builds its view again.
  #snip("../polaroid_iced/src/board.rs", part("/// Shows the cards from", end: ") -> Self {"))
  #example("iced/board.rs", "a_board_shows_its_cards_from_the_view_it_is_given")
- *A board that is given no view shows all its cards, and tells from where.* The board alone knows
  its size, so it works that view out itself, from the first draw on, and tells it once, at the
  first event that reaches it. The cards lie in its middle and are never drawn larger than they are
  for it, and a board with none tells the view of its corner.
  #snip("../polaroid_iced/src/board/arrange.rs", item("given"))
  #example("iced/board.rs", "a_board_that_is_given_no_view_shows_all_its_cards_and_tells_from_where")
- *A pan is told once at its release, and a turn of the wheel as it comes.* A window needs the view
  to put a new card under the cursor.
  #example("iced/board.rs", "a_pan_is_told_once_at_its_release_and_a_turn_of_the_wheel_as_it_comes")
- *A card is drawn where the view puts it, as large as it is zoomed.* The test reads the pixels
  of the software renderer, which every test of the toolkit draws with.
  #example("iced/board.rs", "a_card_is_drawn_where_the_view_puts_it_as_large_as_it_is_zoomed")
- *What scrolls in a card shows its bar in the card, wherever the card lies.* iced takes no place of
  a widget to be negative, so each card is laid out at the origin and brought to its place as it is
  drawn, pressed and asked.
  #snip("../polaroid_iced/src/board/state.rs", item("within"))
  #example("iced/board.rs", "what_scrolls_in_a_card_shows_its_bar_in_the_card_wherever_the_card_lies")
- *What a card opens is panned and zoomed with it.* A list to pick from opens over the window,
  outside its card; the board hands it on drawn at the card's zoom, and taking a press where it
  is drawn.
  #example("iced/board.rs", "what_a_card_opens_is_panned_and_zoomed_with_it")
- *What a card holds is found where it is drawn, on a board away from the window's corner too.*
  An operation asks each widget where it is, and a test finds a text to press by one. Each card
  is laid out at the origin, so the board tells an operation each place as the card's own place and
  the view put it on the screen, and so does what a card opens. In the window the board lies under a
  bar, so a place among the cards is not the same as a place on the screen.
  #snip("../polaroid_iced/src/board/placed.rs", item("Placed"))
  #example("iced/board.rs", "what_a_card_holds_is_found_where_it_is_drawn_on_a_board_away_from_the_corner")

=== Wires and ports

#snip("../polaroid_iced/src/board/card.rs", item("inputs", body: false), item("outputs", body: false))
#snip("../polaroid_iced/src/board/wire.rs", item("Wire"))

A card is given its ports as plain data too: how far below its top each input lies on its left
edge and each output on its right. A wire names two cards by their keys and a port of each, and
its ends are found by those keys in the board's map, so a wire costs two lookups however many
cards there are, and it is drawn also when a card it ends at is out of view.

- *A wire is dragged from an output to an input of another card, and a right press unwires.* The
  board tells the wire that was let go on an input and the input that took a right press, and
  changes nothing itself: the wires it draws are the ones it is given. A press within a port's
  width of its edge is on the port, and on the nearest where two are near.
  #example("iced/wires.rs", "a_wire_is_dragged_from_an_output_to_an_input_of_another_card_and_a_right_press_unwires")
- *A drag from an input moves nothing.* A wire is taken at its output, and what is selected
  stays so.
  #example("iced/wires.rs", "a_drag_from_an_input_moves_nothing")
- *A port is no smaller to a press on the screen when it is zoomed far out.*
  #example("iced/wires.rs", "a_port_is_no_smaller_to_a_press_on_the_screen_when_it_is_zoomed_far_out")
- *A press on a port is not given to what the card holds,* so a port that lies on a field or a
  button of its card still starts a wire.
  #example("iced/wires.rs", "a_press_on_a_port_is_not_given_to_what_the_card_holds")
- *A wire is drawn between its ports, under the cards, and follows a card that is dragged.* A
  wire leaves its output and enters its input level.
  #example("iced/wires.rs", "a_wire_is_drawn_between_its_ports_under_the_cards_and_follows_a_card_that_is_dragged")
- *The wires are drawn anew when the view moves, and when the theme is another.* Between those
  the board keeps their drawing: a frame in which only the cursor moved, or in which a field of a
  card was typed in, draws the wires it has. Where each wire ends is worked out when the view is
  built and compared with what was drawn, and only the wires in view are drawn.
  #snip("../polaroid_iced/src/board/wire.rs", item("string"))
  #example("iced/wires.rs", "the_wires_are_drawn_anew_when_the_view_moves_and_when_the_theme_is_another")

=== The edge of a card

#snip("../polaroid_iced/src/board/card.rs", item("resizable", body: false), item("ring", body: false), item("marks", body: false))

- *A grip dragged resizes its card to no less than its least, and is told at its release.* The
  lower right corner of a card that is resizable is its grip. While it is held the board lays
  that one card out at the size the grip makes it, and no other; the window is told the size once,
  when the grip is let go.
  #example("iced/edges.rs", "a_grip_dragged_resizes_its_card_to_no_less_than_its_least_and_is_told_at_its_release")
- *A grip is no smaller to a press on the screen when its card is zoomed far out.*
  #example("iced/edges.rs", "a_grip_is_no_smaller_to_a_press_on_the_screen_when_its_card_is_zoomed_far_out")
- *The ring of a card is no thinner on the screen when it is zoomed far out.* A ring is the
  status of what the card stands for, in a colour the window gives, and is to be told apart on
  a card a few pixels wide.
  #example("iced/edges.rs", "the_ring_of_a_card_is_no_thinner_on_the_screen_when_it_is_zoomed_far_out")
- *Each mark of a card is a ring around it, and the next is around the last.* A mark is
  a colour the window gives for something the card bears, and a card has as many as it
  bears; they lie outside its edge, so they never hide the ring of its status.
  #example("iced/edges.rs", "each_mark_of_a_card_is_a_ring_around_it_and_the_next_is_around_the_last")

What the board draws on a card itself, the ring, the ports and the grip, it draws in the
window's own measure and not under its zoom. iced's software renderer, which draws where there
is no graphics card and in every test, scales the place of a shape under a zoom and not the
width of its border or the roundness of its corners; the other renderer scales all three.

#snip("../polaroid_iced/src/board/adorn.rs", item("adorn"))

=== The selection

#snip("../polaroid_iced/src/board/card.rs", item("selected", body: false))

Which cards are selected is the window's to keep: it gives each card as selected or not, and
the board tells the keys of all that are selected after a gesture changed them.

- *A press on a card selects it alone, and a click on one of the selected ones too.* A drag of a
  selected card keeps them all, so the board waits for the release to tell which it is.
  #example("iced/select.rs", "a_press_on_a_card_selects_it_alone_and_a_click_on_one_of_the_selected_ones_too")
- *A press that a card takes selects and raises the card too.* A field, a button or a table on a
  card takes the press after the card had it.
  #example("iced/select.rs", "a_press_that_a_card_takes_selects_and_raises_the_card_too")
- *A press on a port selects nothing.* A wire is drawn between two cards, and is no choice of
  either: what was selected stays so while it is dragged and after.
  #example("iced/select.rs", "a_press_on_a_port_selects_nothing")
- *A press with Shift selects a card, or lets it go.* It lets go only where nothing on the card
  takes the press.
  #example("iced/select.rs", "a_press_with_shift_selects_a_card_or_lets_it_go")
- *A box dragged with Shift from no card adds the cards it touches.*
  #example("iced/select.rs", "a_box_dragged_with_shift_from_no_card_adds_the_cards_it_touches")
- *A click on no card lets all go, and a pan does not.*
  #example("iced/select.rs", "a_click_on_no_card_lets_all_go_and_a_pan_does_not")
- *The selected cards go along with one of them that is dragged, and one move is told.* The
  board draws them all where the drag takes them; the window, which knows which are selected,
  moves each by the distance it is told for the one.
  #example("iced/select.rs", "the_selected_cards_go_along_with_one_of_them_that_is_dragged_and_one_move_is_told")
- *A halo tints what lies around a selected card,* and leaves the ring of its status to be seen.
  #example("iced/select.rs", "a_halo_tints_what_lies_around_a_selected_card")
- *A right press on the background or on a selected card tells where to open a menu:* the
  point among the cards, where what the menu adds is to lie. A card that is not selected has no
  menu of the board; what it holds may take the press for itself.
  #example("iced/select.rs", "a_right_press_on_the_background_or_on_a_selected_card_tells_where_to_open_a_menu")

== The menu <iced-menu>

#snip("../polaroid_iced/src/menu.rs", item("Item"), item("menu"), item("Menu"), item("State"))
#snip("../polaroid_iced/src/menu/lists.rs", item("seen"), item("turned"), item("heads_for"), item("is_between"))

`menu` is a list of groups at a point of the room it is given, which is all it lies over: the
whole window, in the editor. The group under the cursor opens its items in a second list beside
it. It reads no line by a number it did not check, and it has keys. A line may say
something at its end, as its shortcut.

- *The group under the cursor opens its items beside it, and a press on one tells it.* The
  open group and the item under the cursor are lit.
  #example("iced/menu.rs", "the_group_under_the_cursor_opens_its_items_beside_it_and_a_press_on_one_tells_it")
- *A cursor on its way to the items may cross other groups.* While it moves inside the
  triangle of where it last was and the two near corners of the open list, the open group
  stays open; a move out of the triangle, as straight down the groups, opens what it is on.
  #example("iced/menu.rs", "a_cursor_on_its_way_to_the_items_may_cross_other_groups")
- *A press beside the lists closes the menu, and a right press there is left to what lies
  under,* so that a right press elsewhere on a board opens the menu there.
  #example("iced/menu.rs", "a_press_beside_the_lists_closes_the_menu_and_a_right_press_there_is_left_to_what_lies_under")
- *The arrow keys move along the lists, Enter tells and Escape closes.* Up and down go around
  the ends of a list, right and Enter go into the items of a group, and left goes back.
  #example("iced/menu.rs", "the_arrow_keys_move_along_the_lists_enter_tells_and_escape_closes")
- *While a menu is open every key is its own.* A key that moves nothing in it is taken all the same,
  so that none is pressed for what lies behind the menu.
  #example("iced/menu.rs", "while_a_menu_is_open_every_key_is_its_own")
- *The lists are moved to lie inside the room, and the items open on the side that has it.*
  #example("iced/menu.rs", "the_lists_are_moved_to_lie_inside_the_room_and_the_items_open_on_the_side_that_has_it")
- *A list longer than its room shows the lines that fit, and the wheel and the keys move it.* A bar
  at its right says which of its lines are in sight, and the line the keys light is one of them.
  #example("iced/menu.rs", "a_list_longer_than_its_room_shows_the_lines_that_fit_and_the_wheel_and_the_keys_move_it")
- *The items are no wider than the side they open on, so the groups stay in sight.* A line that is
  longer is cut at its end.
  #example("iced/menu.rs", "the_items_are_no_wider_than_the_side_they_open_on_so_the_groups_stay_in_sight")

#snip("../polaroid_iced/src/aim.rs", item("aim"), item("update"))

What opens at a press has to know where in the window the press was, and what is pressed may lie in
a list that scrolls or on a zoomed board. `aim` around all of it tells the point of every right
press, and takes none.

- *What aims tells where a right press is before what it holds hears of the press.* A left press is
  told by what lies there alone.
  #example("iced/aim.rs", "what_aims_tells_where_a_right_press_is_before_what_it_holds_hears_of_the_press")

== What is said under the cursor

#snip("../polaroid_iced/src/hint.rs", item("told"), item("Help"), item("of"), item("beside"), item("at"), item("said"))

`told` wraps a widget so that it says a line over itself while the cursor rests on it. Where
there is nothing to say it shows nothing, and wraps the widget all the same. A tile says so what
is wrong with its node (@gui). `Help` is the one place that decides whether what a thing is for
is said: a window holds one, hands it to all it draws, and each thing wraps itself with
`Help::of` and its sentence. That is said under the thing, where what is said of a fault, over
it, is not hidden. The label of a line wraps itself with `Help::beside` in its place, and says it
at its left: the lines under it are what a person reads next.

- *A field keeps the focus when something comes to be said of it,* and when it goes: iced knows a
  field again by its place in the tree, so what wraps it is there with help on and with help off.
  #example("iced/hint.rs", "a_field_keeps_the_focus_when_something_comes_to_be_said_of_it")
- *What a thing is for is said on its side of it, and where the most room is if it does not fit
  there.* So a button at an edge of the window is still seen.
  #example("iced/hint.rs", "what_a_thing_is_for_is_said_on_its_side_of_it_and_where_the_most_room_is_if_it_does_not_fit_there")
- *The label of a line says what the line is for beside itself.*
  #example("iced/hint.rs", "the_label_of_a_line_says_what_the_line_is_for_beside_itself")
- *What is said is as wide as its words, up to a width at which they wrap.* So a digit stands over
  the thing it is said of.
  #example("iced/hint.rs", "what_is_said_is_as_wide_as_its_words_up_to_a_width_at_which_they_wrap")
- *What is said breaks within a word that is wider than its box,* as the code of a long expression
  is one word. So all of it stands in the box.
  #example("iced/hint.rs", "what_is_said_breaks_within_a_word_that_is_wider_than_its_box")

== What a press tells <iced-press>

#snip("../polaroid_iced/src/press.rs", item("pressed"), item("handle"), item("right_pressed"))

`pressed` and `handle` wrap a widget in the area of iced that tells of the pointer, and give a
name to what a window asks of it. A badge, a head and a name are pressed. A grip, a pill and a
label are handles: what lifts cannot wait for the button to be let go, as the carry begins with
the press.

- *What is pressed tells at the press, and a button when it is let go.*
  #example("iced/press.rs", "what_is_pressed_tells_at_the_press_and_a_button_when_it_is_let_go")
- *A second press in a row tells after what each press tells.* So what a press does is what a
  second press can follow.
  #example("iced/press.rs", "a_second_press_in_a_row_tells_after_what_each_press_tells")
- *A press that is told is taken, and what it lies on hears nothing of it.*
  #example("iced/press.rs", "a_press_that_is_told_is_taken_and_what_it_lies_on_hears_nothing_of_it")
- *A button given a press keeps it, and a button given none leaves it to what is pressed.* So
  a badge that is pressed twice is no button, and a sign that only shows may be one.
  #example("iced/press.rs", "a_button_given_a_press_keeps_it_and_a_button_given_none_leaves_it_to_what_is_pressed")
- *A handle shows the hand that grabs while the pointer is over it.* What it wraps keeps a
  pointer of its own.
  #example("iced/press.rs", "a_handle_shows_the_hand_that_grabs_while_the_pointer_is_over_it")
- *A right press is told and taken, and a left one is left to what is held.* A line of the
  clipboard is a button, and a right press on it names what it holds.
  #example("iced/press.rs", "a_right_press_is_told_and_taken_and_a_left_one_is_left_to_what_is_held")

== What is let go on <iced-target>

#snip("../polaroid_iced/src/target.rs", item("target"))

`target` wraps what something that is carried is let go on: a slot, the line of an entry, the
sidebar. What none of these names tells, as the point of the pointer or the wheel, a window asks
of iced's `mouse_area` where it draws the thing.

- *A target tells that the pointer moves over it, and that the button is let go on it.*
  #example("iced/target.rs", "a_target_tells_that_the_pointer_moves_over_it_and_that_the_button_is_let_go_on_it")
- *A target that is told nothing tells nothing, and is the same widget.* What it wraps keeps
  what it holds, a field its focus, when something is lifted or let go.
  #example("iced/target.rs", "a_target_that_is_told_nothing_tells_nothing_and_is_the_same_widget")
- *What a target tells is not taken, and a target around it tells after it.* So a window that takes
  the first drop it hears of gives it to the innermost place.
  #example("iced/target.rs", "what_a_target_tells_is_not_taken_and_a_target_around_it_tells_after_it")

== Signs

#snip("../polaroid_iced/src/sign.rs", item("Sign"), item("signed"), item("large"), item("offered"), item("grip"), item("sized"))

A sign is what a small round button shows in place of a word: the three controls of a card, its
cross, the sun and moon of a bar, the two arrows of a step back and one forward, the lens of the
glass, and the grip of a line that is dragged. It is drawn, each as a few lines on a canvas, and not
set in a face, so no face has to hold it and it is as crisp as a line of the board. `signed` gives
the button with no message; what a press tells is the caller's. `large` gives one as tall as a pill,
its sign as much larger. `offered` gives a tonal one as tall as a pill, with the message it has now,
if it has one. `grip` gives the six dots for a line of code, where a round button would make the
line taller and cost it three letters. The styles of buttons are in `theme::button`, and each is one
colour of the scheme with the colour of its content laid over it while it is hovered or pressed.

#snip("../polaroid_iced/src/theme/button.rs", item("filled", body: false), item("icon", body: false), item("danger", body: false), item("styled"))

A button beside the one that matters most is tonal, a toggle is filled while it is on, and
buttons that belong together lie in one pill, whose sides that meet are barely round.

#snip("../polaroid_iced/src/theme/button.rs", item("tonal", body: false), item("selected"), item("Segment"), item("segment"))

- *A button that takes no press is quiet whatever its role, and its word reads:* all of them are
  written in the colour of an outline, on one ground. What has no ground of its own has none
  here either, and a plain sign is drawn as ever.
  #example("iced/theme.rs", "a_button_that_takes_no_press_is_quiet_whatever_its_role_and_its_word_reads")
- *A sign is a small round button that tells its message when it is pressed.*
  #example("iced/sign.rs", "a_sign_is_a_small_round_button_that_tells_its_message_when_it_is_pressed")
- *A sign is filled with the primary colour while it is on, and a cross is never:* it deletes,
  and is in the colour of an error whatever it is told.
  #example("iced/sign.rs", "a_sign_is_filled_with_the_primary_colour_while_it_is_on_and_a_cross_is_never")
- *A sign that is offered tells its message, and is pale and takes no press where it has none.*
  #example("iced/sign.rs", "a_sign_that_is_offered_tells_its_message_and_is_pale_and_takes_no_press_where_it_has_none")
- *The grip of a line of code is no wider than its dots, and as tall as the line.* A point
  lies around the dots, so the grip costs its line little more than a letter and none of its
  height.
  #example("iced/sign.rs", "the_grip_of_a_line_of_code_is_no_wider_than_its_dots_and_as_tall_as_the_line")

== Icons

#snip("../polaroid_iced/src/icon.rs", item("Icon"), item("icon"))

An icon is a small picture of boxes and the lines between them, given in the measure of what it
pictures. It is drawn in the middle of its room, as large as the room takes and at no more than
the most it is given of its measure, on half pixels so that a line of one point is crisp. A box
is filled as the well it lies in, so it hides what of a line lies under it. The window draws the
plate of a tile so (@gui).

== The switch <iced-switch>

#snip("../polaroid_iced/src/switch.rs", item("switch"), item("Switch"), item("Stop"), item("State"))

A switch is stops side by side in a track, and a thumb at the one that is chosen. Which is
chosen is the window's to keep: the switch is given the index and tells what the window gave
the stop that is pressed. The thumb slides to its stop in 200 ms, is filled in the colour of
the role its stop was given, and glows in it; between two stops it is of both their colours.
A widget of the toolkit reads no clock, so the thumb stands at its stop until the first frame
says what time it is.

#snip("../polaroid_iced/src/switch/update.rs", item("react"), item("released"))

- *A press on another stop chooses it.*
  #example("iced/switch.rs", "a_press_on_another_stop_chooses_it")
- *A press on the chosen stop tells nothing, unless it is a button.* A stop may be given a
  second message: once the thumb is there it is a button that tells it, and while the thumb
  is elsewhere the stop is outlined as one.
  #example("iced/switch.rs", "a_press_on_the_chosen_stop_tells_nothing_unless_it_is_a_button")
- *A press let go off its stop tells nothing.*
  #example("iced/switch.rs", "a_press_let_go_off_its_stop_tells_nothing")
- *The thumb dragged across goes to the stop it is let go nearest.*
  #example("iced/switch.rs", "the_thumb_dragged_across_goes_to_the_stop_it_is_let_go_nearest")
- *What a stop shows takes a drag up, and the thumb does not follow.* What a stop shows is
  any widget and sees every event first; a drag it takes is not the thumb's, and one the thumb
  took is not shown to it.
  #example("iced/switch.rs", "what_a_stop_shows_takes_a_drag_up_and_the_thumb_does_not_follow")
- *Every stop is as wide as the widest.*
  #example("iced/switch.rs", "every_stop_is_as_wide_as_the_widest")
- *The thumb is filled in the colour of its stop, and the other stops lie in the track.*
  #snip("../polaroid_iced/src/switch/draw.rs", item("thumb"), item("paint"))
  #example("iced/switch.rs", "the_thumb_is_filled_in_the_colour_of_its_stop_and_the_other_stops_lie_in_the_track")

== What is dragged to adjust it <iced-scrub>

#snip("../polaroid_iced/src/scrub.rs", item("scrub"), item("Scrub"), item("on_scrub"), item("steps"))

`scrub` wraps a widget so that a drag up from it steps more and one down less, as a slider is
dragged; a press alone is left to what it holds. It tells how many steps a drag went since the
frame before, and what a step is worth is the window's to say. Only a drag up
or down counts; one across tells nothing.

- *A slow drag up tells a step every few pixels, and one down takes them back.* A step is six
  pixels, and the part of one that a drag ends on is kept for the next.
  #example("iced/scrub.rs", "a_slow_drag_up_tells_a_step_every_few_pixels_and_one_down_takes_them_back")
- *A faster drag tells more steps of the same pixels:* evenly up to 200 pixels a second, so a
  value is set exactly, and beyond that more by the power of one and a half, to forty times at
  the most, so that a far value is not many drags away.
  #example("iced/scrub.rs", "a_faster_drag_tells_more_steps_of_the_same_pixels")
- *A drag tells once a frame, however often it is moved,* so that what the window builds of
  the answer is there to see before the next is told.
  #example("iced/scrub.rs", "a_drag_tells_once_a_frame_however_often_it_is_moved")
- *A press that hardly moves is left to what it holds.*
  #example("iced/scrub.rs", "a_press_that_hardly_moves_is_left_to_what_it_holds")

== The split <iced-split>

#snip("../polaroid_iced/src/split.rs", item("split"), item("Split"), item("rooms"), item("line"))

`split` lays a side on the left of a main part, with an edge between them. The edge lights up under
the cursor and is dragged, and the
width it was dragged to is the widget's own to keep, so the window holds nothing of it.

- *The side is as wide as a pane and the main part has the rest.*
  #example("iced/split.rs", "the_side_is_as_wide_as_a_pane_and_the_main_part_has_the_rest")
- *The edge is dragged to make the side wider or narrower,* and stays where it was let go.
  #example("iced/split.rs", "the_edge_is_dragged_to_make_the_side_wider_or_narrower")
- *Neither part is dragged narrower than the least of a pane.*
  #example("iced/split.rs", "neither_part_is_dragged_narrower_than_the_least_of_a_pane")
- *A hidden side gives the main part all the room,* and what the main part keeps stays.
  #example("iced/split.rs", "a_hidden_side_gives_the_main_part_all_the_room")

== Fields

#snip("../polaroid_iced/src/field.rs", item("field"))
#snip("../polaroid_iced/src/narrow.rs", item("pick"))
#snip("../polaroid_iced/src/theme/field.rs", item("Tone"), item("typed"))

A field to type in and a pick are the toolkit's own, drawn alike: a well with an outline. The
outline says how the value stands before it says what the field is doing, so a value that is
refused stays outlined as an error while it is typed in.

- *A field is outlined as its value stands, and a default is written quietly.*
  #example("iced/field.rs", "a_field_is_outlined_as_its_value_stands_and_a_default_is_written_quietly")
- *A pick shows its placeholder until it holds one of what it offers, and tells a pick.*
  #example("iced/field.rs", "a_pick_shows_its_placeholder_until_it_holds_one_of_what_it_offers_and_tells_a_pick")
- *A pick opens the list that a pick of code has,* described below: under it where its lines fit, as
  wide as the longest of them, and whole in the window. It is a pick of code in a well, with an
  arrow, so it is typed in to narrow what it offers.
  #example("iced/field.rs", "a_pick_opens_the_list_that_a_pick_of_code_has")

#snip("../polaroid_iced/src/field.rs", item("gives"), item("fit"), item("given"), item("fitted"), item("word"))
#snip("../polaroid_iced/src/theme/button.rs", item("word"))

A line of code is read as it is written, so a field and a pick that stand on one are as wide
as what they show and no wider, a field with room for the caret. They have no well, so what
they lie on shows through them. A field has `CODE` about what it holds, which is little; the
pick is outlined only while the cursor is on it or it is open. A pick in a well is as wide as what
it shows too, and has an arrow; the pick of code has none. A word of code is a button with the
room and the outline of such a pick, for what a press turns into another: it is in the primary
colour, which says that it is pressed and not typed.

- *A field and a pick of code are as wide as what they show.*
  #example("iced/field.rs", "a_field_and_a_pick_of_code_are_as_wide_as_what_they_show")
- *What a field of code shows stands in its middle,* the room for the caret half on either
  side of it.
  #example("iced/field.rs", "what_a_field_of_code_shows_stands_in_its_middle")
- *A field of code shows all of what is typed into it.* Its line is laid out in the room its
  parent gives, and not in that of the text before the key: so a key pushes nothing aside under
  the outline, and the field is then as wide as what it holds. A room without end is given one,
  since a text that reads from the right is laid out from there.
  #example("iced/field.rs", "a_field_of_code_shows_all_of_what_is_typed_into_it")
- *A value of code that its line has no room for reads its two ends,* around three dots, so that it
  says that it is cut, in the middle of its room, so that no blank at its end reads as a space.
  What stands beside it on its line has its room first, and what is left is the value's: a bracket
  or a sign after it stays in sight. Of several on one line each is handed an equal share in their
  order, and a later one what an earlier one left.
  #example("iced/field.rs", "a_value_of_code_that_its_line_has_no_room_for_reads_its_two_ends")
- *A cut value has all of the line that a short one and a plus after it leave:* what is no longer
  than about twelve letters keeps its room, and takes no share that it does not fill.
  #example("iced/field.rs", "a_cut_value_has_all_of_the_line_that_a_short_one_and_a_plus_after_it_leave")
- *A value that its floor makes wider than its share is typed in over all its width.*
  #example("iced/field.rs", "a_value_that_its_floor_makes_wider_than_its_share_is_typed_in_over_all_its_width")
- *A field of code that is typed in is no wider than its line, and follows its caret there.*
  #example("iced/field.rs", "a_field_of_code_that_is_typed_in_is_no_wider_than_its_line_and_follows_its_caret")
- *A press after the dots of a cut value puts the caret at its end,* and one before them where it
  lands: the last letters it reads stand elsewhere once it is typed in.
  #example("iced/field.rs", "a_press_after_the_dots_of_a_cut_value_puts_the_caret_at_its_end")
- *A pick of code has no room at its sides, and its outline lies about it and is pressed as
  it is,* so `pl.` and the data type picked after it read as one word, the outline that
  shows under the cursor moves nothing on the line, and a plus is no smaller to press than
  its outline.
  #snip("../polaroid_iced/src/narrow.rs", item("outlined"), item("layout"))
  #example("iced/field.rs", "a_pick_of_code_has_no_room_at_its_sides_and_its_outline_lies_about_it_and_is_pressed_as_it_is")
- *A pick of code is never cut short,* though a zoomed board draws a name a hair wider than
  it was measured.
  #example("iced/field.rs", "a_pick_of_code_is_never_cut_short")
- *A name that is typed and picked stands where a name that was not typed does.* The line of a pick
  has all the room there is, so no key moves its text aside.
  #example("iced/field.rs", "a_name_that_is_typed_and_picked_stands_where_a_name_that_was_not_typed_does")
- *A name that is taken reads whole at once in the place of a shorter one,* with the pick not
  opened again.
  #example("iced/field.rs", "a_name_that_is_taken_reads_whole_at_once_in_the_place_of_a_shorter_one")
- *A word of code is in the primary colour and outlined under the cursor, and tells its press.*
  #example("iced/field.rs", "a_word_of_code_is_in_the_primary_colour_and_outlined_under_the_cursor_and_tells_its_press")
- *The list of a pick of code is as wide as the longest of what it offers,* so that nothing
  it offers is cut short, however little the pick holds.
  #example("iced/field.rs", "the_list_of_a_pick_of_code_is_as_wide_as_the_longest_of_what_it_offers")

#snip("../polaroid_iced/src/narrow.rs", item("typed_pick"), item("nearest"), item("update"))
#snip("../polaroid_iced/src/theme/field.rs", item("narrowed"))

A pick of code is typed in, so that where there is too much to pick from to read it all,
what it offers is narrowed. It is a widget of its own on iced's text of one line, with a list
of its own. iced's combo box offers what has every word typed in the order it was given, so
that `lt` and Enter take `filter`, which stands before `lt` and has its letters, and it keeps
what is typed where the caller cannot reorder what is offered without losing it; iced's pick
opens a menu as wide as itself and with the room about its lines that it has about what it
shows. This pick keeps what is typed in it, what it offers of that, and how wide it is
meanwhile, and tells a pick alone.

- *A pick that is typed in offers what has every word typed, and Enter and Tab take the
  first.* The words are in any order, whatever stands between them. A word is letters, digits and
  `@`, so a name that is offered after its `@` is found with it. A sign that is
  no word is looked for as it is.
  #example("iced/field.rs", "a_pick_that_is_typed_in_offers_what_has_every_word_typed_and_enter_and_tab_take_the_first")
- *A pick that is opened marks what it holds, and with something typed the nearest.* The arrows go
  on from there, and a name far down the list is in sight. One that holds none of what it offers
  marks the first.
  #example("iced/field.rs", "a_pick_that_is_opened_marks_what_it_holds_and_with_something_typed_the_nearest")
- *A pick that takes what it holds is left and tells nothing,* by Enter, by Tab and by a press on
  the line. What it holds is there already, and may have more to it than its name, which a pick of
  that name would put anew.
  #example("iced/field.rs", "a_pick_that_takes_what_it_holds_is_left_and_tells_nothing")
- *What is typed and reads as something of its own is offered alone as it will be written,
  and told at Enter.* The caller says what does, and how it is written: a number where names
  are picked is no word to pick one by, and the one line says what Enter puts.
  #snip("../polaroid_iced/src/narrow.rs", item("reads"), item("take"))
  #example("iced/field.rs", "what_is_typed_and_reads_as_something_of_its_own_is_offered_alone_as_it_will_be_written_and_told_at_enter")
- *A pick that has nothing by what is typed says so in its list, and takes nothing.* The words are
  pale and never marked, and the names are back as the letters are taken out.
  #example("iced/field.rs", "a_pick_that_has_nothing_by_what_is_typed_says_so_in_its_list_and_takes_nothing")
- *What is offered is the nearer the earlier the first word typed stands in it, and the
  shorter of two alike,* so a name typed in full is the first, before one that starts with
  it and one that has it further in.
  #example("iced/field.rs", "what_is_offered_is_the_nearer_the_earlier_the_first_word_typed_stands_in_it_and_the_shorter_of_two_alike")
- *What has all that is typed as it is typed is nearer than what has its words apart:* an
  underscore parts two words, and the letters after it are found in many a name.
  #example("iced/field.rs", "what_has_all_that_is_typed_as_it_is_typed_is_nearer_than_what_has_its_words_apart")

What it offers is a list of the pick's own: a sheet of lines drawn as a menu's are
(@iced-menu), a line as tall as the pick and what it reads under what the pick reads. iced's menu
opens over its pick wherever there is more room over it than under it, which is in all the
lower half of a window, shows as many lines as that room has, and does not follow the line
that the arrows mark.

- *The list of a pick of code lies under it where its lines fit there, and over it where
  more of them do.*
  #snip("../polaroid_iced/src/narrow.rs", item("overlay"))
  #example("iced/field.rs", "the_list_of_a_pick_of_code_lies_under_it_where_its_lines_fit_there_and_over_it_where_more_of_them_do")
- *A list that would not end in the window under its pick lies left of there,* by as much
  as its lines need.
  #example("iced/field.rs", "a_list_that_would_not_end_in_the_window_under_its_pick_lies_left_of_there")
- *A list shows eight lines at the most, and the line that is marked is one of them.* The
  arrows move the mark, from the last line to the first and back, and the list goes with it.
  #example("iced/field.rs", "a_list_shows_eight_lines_at_the_most_and_the_line_that_is_marked_is_one_of_them")
- *A line that is pressed is taken, and the wheel moves the list under the cursor,* by a
  line at the least, and the line under the cursor is the one that is marked.
  #snip("../polaroid_iced/src/narrow/list.rs", item("update"))
  #example("iced/field.rs", "a_line_that_is_pressed_is_taken_and_the_wheel_moves_the_list_under_the_cursor")
- *A bar beside the longest of what a list offers says where its lines are of all it has,*
  where it has more than show: the list is wider than the longest by the room of the bar.
  #snip("../polaroid_iced/src/narrow/list.rs", item("draw"))
  #example("iced/field.rs", "a_bar_beside_the_longest_of_what_a_list_offers_says_where_its_lines_are_of_all_it_has")
- *A pick that is typed in is as wide as what it shows, and has room for what is typed in
  it:* for the longer of the two, and for the caret after it.
  #example("iced/field.rs", "a_pick_that_is_typed_in_is_as_wide_as_what_it_shows_and_has_room_for_what_is_typed_in_it")
- *A pick that is typed in and left with nothing picked shows what it held.* Pressed, it is
  empty to be typed in, and what it holds is written quietly until something is. It is so too
  where the program gives the focus to something else.
  #example("iced/field.rs", "a_pick_that_is_typed_in_and_left_with_nothing_picked_shows_what_it_held")
- *A step back in a pick takes all that was typed in it, and is left to others where nothing is.*
  What was typed before the pick was left is gone, and a step into it would end the program.
  #example("iced/field.rs", "a_step_back_in_a_pick_takes_all_that_was_typed_in_it_and_is_left_to_others_where_nothing_is")

#snip("../polaroid_iced/src/wrap.rs", item("wrap"), item("Behaviour"))

`apart`, `hear` and `pointing` each wrap a widget and change one thing of it,
which is said below. To all else each is the widget it wraps, with that widget's own tree: what
the widget holds there is held on when one of them comes or goes around it.

What is written on `wrap` is such a widget: every function of iced's `Widget` is handed on to what
it wraps, but for what `Behaviour` holds. That goes to a behaviour, which passes it on too until
it writes it anew.

- *A field keeps the focus when what wraps it comes or goes.*
  #example("iced/wrap.rs", "a_field_keeps_the_focus_when_what_wraps_it_comes_or_goes")

#snip("../polaroid_iced/src/pointing.rs", item("pointing"), item("mouse_interaction"))

A slider of iced shows the hand that grabs and takes no other pointer. On a board that hand
means a card that is dragged, so `pointing` shows another pointer wherever the widget it
holds shows one of its own, and is that widget to all else: the gallery's test pins that the
slider under it still takes its press (@gui-gallery).

- *A slider told another pointer shows it under the cursor, and none beside it.*
  #example("iced/pointing.rs", "a_slider_told_another_pointer_shows_it_under_the_cursor_and_none_beside_it")

#snip("../polaroid_iced/src/field.rs", item("Field"), item("is_focused"), item("follow"), item("layout"), item("update"))

iced's field tells what is typed into it and that Enter was pressed, and not that it was
left. The toolkit's stands on the same line of text of iced's and keeps it itself, the text, the
caret and the focus, so it knows when it loses the focus and when it is given another text. A pick
of code stands on such a line too, and both are followed and drawn alike.

- *A field tells what is typed into it, and that it is left when it loses the focus.*
  #example("iced/field.rs", "a_field_tells_what_is_typed_into_it_and_that_it_is_left_when_it_loses_the_focus")
- *A field that never had the focus is not left.*
  #example("iced/field.rs", "a_field_that_never_had_the_focus_is_not_left")
- *A field whose text is replaced is a new one, with the focus it had and the caret at the end.*
  A line of iced's keeps the steps and the selection of the text before, and a step back, or a key
  over that selection, ends the program where the new text is shorter. So the field takes a new line
  for a text that it is given and did not tell.
  #example("iced/field.rs", "a_field_whose_text_is_replaced_is_a_new_one_with_the_focus_it_had_and_the_caret_at_the_end")
- *A step back in a field lets go what is selected.* iced's line keeps the selection, which may lie
  past the end of the text it leaves, and the next key ends the program there too.
  #example("iced/field.rs", "a_step_back_in_a_field_lets_go_what_is_selected")
- *A step back with Shift held is one forward,* in a field as everywhere. iced's own takes it for
  one more back.
  #example("iced/field.rs", "a_step_back_with_shift_held_is_one_forward")
- *A field that tells when it is left leaves the keys of a step to others, and one that tells
  nothing has steps of its own.* What it tells is written somewhere, and there the steps are kept.
  #example("iced/field.rs", "a_field_that_tells_when_it_is_left_leaves_the_keys_of_a_step_to_others_and_one_that_tells_nothing_has_steps_of_its_own")
- *Enter with the command key is left by a field and by a pick of code.* It enters nothing and
  keeps the focus, and whoever listens beside the widgets has the key.
  #example("iced/field.rs", "enter_with_the_command_key_is_left_by_a_field_and_by_a_pick_of_code")
- *A key with the command key types nothing in a field or a pick, unless Alt is held as well.* iced
  types the character of such a key, as the point of Ctrl+. is one. It is a shortcut, and left to
  whoever listens beside the widgets. With Alt too it types, which is how some keyboards write a
  character, as `@`.
  #example("iced/field.rs", "a_key_with_the_command_key_types_nothing_in_a_field_or_a_pick_unless_alt_is_held_as_well")

#snip("../polaroid_iced/src/apart.rs", item("apart"), item("update"))

A field gives up the focus when it is handed a press that is not on it. iced's stack
hands an event to its top layer and, once the event is taken, to no layer under that one: also
when a widget before the stack took it. A field under a layer then never hears of a press on
another field, and two fields have a caret. `apart` wraps what lies in layers and hands it
every event as one that nothing has taken yet; what the layers take of it is told as ever.

- *A field under a layer gives up the focus at a press that another field took.*
  #example("iced/apart.rs", "a_field_under_a_layer_gives_up_the_focus_at_a_press_that_another_field_took")

#snip("../polaroid_iced/src/hear.rs", item("hear"), item("update"))

`hear` listens around a widget. It is told of every event once the widget has had it, with whether
something took it, and it asks the widget, before that one has a key, whether something in it has
the focus: a key that takes the focus away was still pressed there. It keeps nothing from one event
to the next.

- *What listens around a widget hears every event after the widget, and whether a key was pressed
  while something in it had the focus.*
  #example("iced/hear.rs", "what_listens_around_a_widget_hears_every_event_after_the_widget_and_whether_a_key_was_pressed_while_something_in_it_had_the_focus")

#snip("../polaroid_iced/src/either.rs", item("either"), item("layout"), item("update"))

A line that is wider than the room it has is cut, and what stands at its end is out of reach.
Only the layout knows that room, so `either` takes two drawings of the same thing and lays
out the one its room allows: the first where the width it is given holds all of it, and else
the other. The first says twice how wide it is where nothing holds it in: whole, and where that
is too wide with its values of code cut as its room asks for, but each no more than lightly. It is
drawn as it was when it fitted. The one that is not shown keeps its tree and hears of nothing.

- *Either shows the first where the width it is given holds it, and else the other.*
  #example("iced/either.rs", "either_shows_the_first_where_the_width_it_is_given_holds_it_and_else_the_other")
- *A value of code gives way lightly before the other is shown:* by a quarter of itself at the
  most, and never to less than about twelve letters, so a short one is whole.
  #example("iced/either.rs", "a_value_of_code_gives_way_lightly_before_the_other_is_shown")
- *What holds the focus stays as it is drawn until it is left,* so that what is typed into
  does not move under the caret for what is typed. Where the first is wider than its room then, it
  is laid out in that room.
  #example("iced/either.rs", "what_holds_the_focus_stays_as_it_is_drawn_until_it_is_left")
- *The other is shown whatever the room where it is chosen.* A choice that is made while the
  room chose is told to the same widget, so its tree stays, and with it the focus of a field
  the choice was made in.
  #example("iced/either.rs", "the_other_is_shown_whatever_the_room_where_it_is_chosen")

#snip("../polaroid_iced/src/notch.rs", item("notch"), item("notches"), item("update"))

`notch` wraps a field and asks what the notches it is turned by tell: of the arrow keys up and
down, and of the wheel while the cursor is over it, and only while the field has the focus, so
that a wheel turned to scroll past a number does not change it. With Shift a notch is ten. A
notch that tells something is taken, so nothing scrolls or zooms for it; where it tells
nothing, the keys and the wheel are the field's and its surroundings' as ever.

- *A field tells the notches of the arrow keys and of the wheel over it, ten for one with
  Shift.*
  #example("iced/notch.rs", "a_field_tells_the_notches_of_the_arrow_keys_and_of_the_wheel_over_it_ten_for_one_with_shift")
- *Without the focus, and where a notch tells nothing, the wheel and the keys are as ever.*
  #example("iced/notch.rs", "without_the_focus_and_where_a_notch_tells_nothing_the_wheel_and_the_keys_are_as_ever")

== The table

#snip("../polaroid_iced/src/table.rs", item("Asked"), item("Heading"), item("table", body: false), item("rows", body: false))

The table shows a frame of any size on a card: columns under their names and kinds, rows
numbered on the left. It is a widget that fills what it is given, and draws the cells in view
and no others, so a frame of a million rows costs what a screen of them does. It draws its
stripes and its lines of text itself and not on iced's canvas, whose text the software renderer
cuts off on a board that is not in the window's corner. It holds a part of its rows and asks for the
rest as they come
into view. It asks for cells to be copied by their rows
and columns, since the text of rows it does not hold is the worker's to give. And it takes a key.

- *It says how tall it is with all its rows in view,* which is what a card gives it where it can.
  #example("iced/table.rs", "it_says_how_tall_it_is_with_all_its_rows_in_view")
- *The rows are numbered from 0,* as a fault, the core and Polars count them.
  #example("iced/table.rs", "the_rows_are_numbered_from_0")
- *No number of a row is cut, wherever the table lies.* The numbers take whole pixels, and each is
  set in the width that was measured: the sum of a width and a place can come back a hair short.
  #example("iced/table.rs", "no_number_of_a_row_is_cut_wherever_the_table_lies")
- *The rows in view that it does not hold are asked for once.* The window gives the count of all
  rows and which of them it holds; the rest are drawn as their numbers alone. When rows that are
  not held come into view the table asks for the rows in view, once for each such view, at the
  frame after the scroll, and once more where another count of rows comes.
  #snip("../polaroid_iced/src/table/update.rs", item("lacks"))
  #example("iced/table.rs", "the_rows_in_view_that_it_does_not_hold_are_asked_for_once")
- *The wheel scrolls three rows a notch, and sideways with Shift.*
  #example("iced/table.rs", "the_wheel_scrolls_three_rows_a_notch_and_sideways_with_shift")
- *A table that is all in view leaves the wheel to what it lies on,* which on a board zooms.
  #example("iced/table.rs", "a_table_that_is_all_in_view_leaves_the_wheel_to_what_it_lies_on")
- *The cells selected are asked to be copied, as their rows and columns.* A drag selects from the
  cell pressed to the one reached, and Ctrl+C asks for them while the table has the focus.
  #example("iced/table.rs", "the_cells_selected_are_asked_to_be_copied_as_their_rows_and_columns")
- *A table has the focus from a press on it until a press beside it, or until something else is
  given the focus.* It answers as a field does to whoever asks which widget has the focus, and so a
  key pressed then is no key of what lies around it. It has no keys of its own but Ctrl+C.
  #example("iced/table.rs", "a_table_has_the_focus_from_a_press_on_it_until_a_press_beside_it_or_until_something_else_is_given_the_focus")
- *A press on a cell asks for its row, and on the header for none.*
  #example("iced/table.rs", "a_press_on_a_cell_asks_for_its_row_and_on_the_header_for_none")
- *A dimmed table still scrolls and asks for a pressed row.* A table is dimmed while its rows are
  of a run that is out of date.
  #example("iced/table.rs", "a_dimmed_table_still_scrolls_and_asks_for_a_pressed_row")
- *A table of the same key stays where it is scrolled to when its rows change,* as in Live, where
  one watches a far row while one tunes a number. Where fewer rows came it goes no further than
  the last of them, and what is selected of those gone is let go. Where no rows came it keeps its
  place until they do.
  #example("iced/table.rs", "a_table_of_the_same_key_stays_where_it_is_scrolled_to_when_its_rows_change")
- *A table of another key starts unscrolled, with nothing selected.* Where a table is scrolled to
  is kept in iced's widget tree by its place there, so the table of another frame that comes to
  the same place would be scrolled as the one before it: the key says which frame it is of.
  #snip("../polaroid_iced/src/table/view.rs", item("View"))
  #example("iced/table.rs", "a_table_of_another_key_starts_unscrolled_with_nothing_selected")
- *A cell of several lines is drawn on one,* as a row is one line high.
  #example("iced/table.rs", "a_cell_of_several_lines_is_drawn_on_one")
- *A time to its second and a number of 19 digits are read whole,* as is a time to its sixth
  decimal: every column is 200 wide. A time to its ninth decimal and a longer text are cut, and
  end in dots. What is copied is whole.
  #example("iced/table.rs", "a_time_to_its_second_and_a_number_of_19_digits_are_read_whole")
- *A null is told from an empty text and from the word.* It reads `null` in the quiet ink of the
  kinds, and an empty text is blank.
  #example("iced/table.rs", "a_null_is_told_from_an_empty_text_and_from_the_word")
- *No more of a cell is read than its column can show,* so a very long text costs as
  little as a word, and the rest of a long list is passed over unwritten. A text within a list or
  a struct is made whole first. What is copied is asked of the worker, and is whole.
  #example("iced/table.rs", "no_more_of_a_cell_is_read_than_its_column_can_show")

The numbers of the rows are measured once for a count of rows and kept with the view, and
not at every event.

== What is drawn anew <iced-anew>

#snip("../polaroid_iced/src/unseen.rs", item("unseen"))

Where no graphics card draws, iced draws anew only what changed. It takes a text to lie right of
and below the point it is set at, so of a number that ends at its point it drew nothing anew, and
the old number stayed; of a text with its point in the middle of its height the upper half
stayed. Over such texts lies a quad that shows nothing and has another colour for other texts, so
that all it covers is drawn anew.

- *A table is drawn anew as a whole when its numbers change.*
  #example("iced/anew.rs", "a_table_is_drawn_anew_as_a_whole_when_its_numbers_change")
- *A table is drawn anew as a whole when it holds other rows,* also where they read the same.
  #example("iced/anew.rs", "a_table_is_drawn_anew_as_a_whole_when_it_holds_other_rows")
- *A pick is drawn anew as a whole when it holds another thing.* So is one that holds none of
  what it offers and reads another text in its place.
  #example("iced/anew.rs", "a_pick_is_drawn_anew_as_a_whole_when_it_holds_another_thing")
- *A pick is drawn anew as a whole when its value stands otherwise,* which another ink shows.
  #example("iced/anew.rs", "a_pick_is_drawn_anew_as_a_whole_when_its_value_stands_otherwise")
- *The list of a pick is drawn anew as a whole when a letter is typed.*
  #example("iced/anew.rs", "the_list_of_a_pick_is_drawn_anew_as_a_whole_when_a_letter_is_typed")

== What an event costs

The design promises what each event costs on the window's thread, and the toolkit keeps its
part of that promise by tests that count. They are of a board of 300 boxes, each wired to the
next, of which 24 reach into the window: a test counts the boxes built and the messages told.

- *A view builds the boxes in view and not the 300.*
  #example("iced/cost.rs", "a_view_builds_the_boxes_in_view_and_not_the_300")
- *A move of the cursor tells nothing and builds no box,* over boxes, their ports and grips, and
  the room between them. What it costs is one search of the boxes in view for the one under it.
  #example("iced/cost.rs", "a_move_of_the_cursor_tells_nothing_and_builds_no_box")
- *A box dragged is one message at its release, and builds no box.*
  #example("iced/cost.rs", "a_box_dragged_is_one_message_at_its_release_and_builds_no_box")
- *A corner dragged is one message at its release, and builds no box while it is held.* The one
  box is laid out again at each step, and at the release the boxes in view once.
  #example("iced/cost.rs", "a_corner_dragged_is_one_message_at_its_release_and_builds_no_box_while_it_is_held")
- *A pan builds boxes when it brings some in, and is one message, as a turn of the wheel is.* On the
  message the window builds its view, and with it the boxes in view, once.
  #example("iced/cost.rs", "a_pan_builds_boxes_when_it_brings_some_in_and_is_one_message_as_a_turn_of_the_wheel_is")

That a drag goes on through a view built in its middle is pinned with the board's own rules
above. The same board is a window to try by hand, with a table of a million rows in its first
box: `cargo run --example boxes`.
