// The chapter of the plot spec: a plot as data, the rows of its figures, and the pictures drawn of them.
#import "../docs_polaroid/figures.typ": *

= The plot spec <zink-spec>

The crate `zink_spec` draws plots from a spec: a plot written as data and read from JSON, whose
channels are Polars expressions. Given a frame, it plans one row for each figure and a column
`plot` with that row's picture. It is the one crate of Zink's that knows Polars, and it draws
with `zink_figure`, and the one that was read against polaroid's code standard (@zink-care).
polaroid's block `plot` is one file over it.

- *The crate shows four functions,* beside `Plot`, the types of its fields, and `Error`. `valid`
  judges a spec alone. `plan` returns the rows of each figure of a frame, with the column `plot`,
  and calls `valid` first. `draw` returns the figure of each row, and `picture` the bytes of one
  row's picture.
- *An error is a place and a reason:* `at`, the JSON pointer of the field of the spec it is
  about, such as `/layers/0/x`, where it is about one, and `why`. This chapter says a spec or a
  channel "is refused" where a function returns such an error, and where serde cannot read the
  spec from its JSON.
- *"Above the plot" means before the frame reaches `plan`.* The crate was written for a pipeline
  of frames, in which the plot is one step: what this chapter and the texts of its errors call a
  `sort` or a `group_by` above the plot is done to the frame before it is planned.
- *A channel is a field of a layer that says what is drawn, such as `x` or `hue`, and it is a
  Polars expression,* so a computation such as a filter needs no step of its own,
  and an aggregation such as `first()` says "one value per figure".
- *`figures` says what a figure is drawn of, and is required:* `"row"`, each row alone, or
  `{"by": [...]}`, each group of rows with the same keys, in the order the groups first come, not
  sorted. A `sort` above the plot orders the figures, so the spec has no order of its own. A spec
  without `figures` is refused with "missing field \`figures\`".
  #example("../docs_zink/zink_spec/args.rs", "a_plot_names_its_figures")
- *A frame of no rows gives no figure, with keys or without:* `{"by": []}` draws all rows as one
  figure, and none where there are none.
  #example("../docs_zink/zink_spec/plan.rs", "a_frame_of_no_rows_gives_no_figure_with_keys_or_without")
- *A plan reads no rows and draws nothing:* its column `plot` is Binary whatever the format, and
  the pictures are drawn when the plan is collected.
  #example("../docs_zink/zink_spec/columns.rs", "a_plan_and_its_columns_draw_nothing_so_a_row_that_cannot_be_drawn_plans")
- *A value of a `hue` keeps its colour in every figure,* since its place is among the values
  of the whole frame.
- *A legend lists the values its figure draws,* in those colours: a value whose items all have
  a null position, such as a hill's span in a case without a hill, is left out of the legend,
  and a mark that draws no item is not made, so each entry shows the mark that draws it. Under
  `auto` the legend shows when the figure's rows have two values or more, even if it draws one;
  a legend with nothing drawn is left out.
  #example("../docs_zink/zink_spec/legends.rs", "a_legend_lists_the_values_its_figure_draws_in_the_colours_of_the_whole_frame")
  #example("../docs_zink/zink_spec/legends.rs", "under_auto_a_figure_that_draws_one_of_several_values_keeps_its_legend")
  #example("../docs_zink/zink_spec/legends.rs", "a_legend_with_nothing_drawn_is_left_out")

Each rule below is pinned by a test in `docs_zink/zink_spec`, named after the rule. The tests read
rows written as JSON into a frame, and collect the rows of `plan` with the streaming engine. What
polaroid's block adds to the spec is the chapter "Plots" of polaroid's handbook.

== The spec

A spec is its figures, its layers of marks, a title, two axes, the colours, a theme and the size
and format of each picture. A layer is a mark and the channels it is drawn of: `line`, `dots`,
`rect` from `x` to `x2` and `y` to `y2`, `rule_x` down the plot at each `x`, `rule_y` across it
at each `y`, `cells` of an even grid, a `bar` from 0 to `y` at each `x`, and a `segment` from
(`x`, `y`) to (`x2`, `y2`). A line of `x` over `y`, a figure for each row:

```json
{"figures": "row",
 "layers": [{"mark": "line", "x": {"Column": "x"}, "y": {"Column": "y"}}]}
```

#snip("../zink_spec/src/spec.rs", item("Plot", body: false))

- *A layer is one object: its `mark` and the fields that mark takes,* as its row of this table
  says. A field the mark does not take is refused at that field, and so is one that it
  requires and that is not given; `valid` judges both, and `draw` calls it first.

  #table(columns: 3, [*mark*], [*requires*], [*takes besides*],
    [`line`], [`x y`], [`hue series tip colour opacity linewidth dash`],
    [`dots`], [`x y`], [`hue tip colour opacity size shape marker fillstyle dodge x_group`],
    [`rect`], [], [`x x2 y y2 hue tip colour opacity`],
    [`rule_x`], [`x`], [`y y2 colour opacity linewidth dash`],
    [`rule_y`], [`y`], [`x x2 colour opacity linewidth dash`],
    [`cells`], [`x y hue`], [`tip`],
    [`bar`], [`x y`], [`hue tip dodge x_group`],
    [`segment`], [`x x2 y y2`], [`hue tip colour opacity linewidth dash`])
  #example("../docs_zink/zink_spec/marks.rs", "every_field_of_every_mark_is_drawn_or_refused_at_its_place_as_the_table_says")
  #example("../docs_zink/zink_spec/marks.rs", "draw_refuses_what_valid_refuses_before_it_reads_a_row")
- *The compiler keeps the table whole:* `Mark::row` matches every mark with no wildcard, and
  `Layer::given` destructures every field with no rest, so a new mark or field does not build
  until the table has it.
- *A `colour` beside a `hue` is refused at the `colour`,* since the hue gives each value its
  colour and `colours` names one for a value.
  #example("../docs_zink/zink_spec/marks.rs", "a_colour_beside_a_hue_is_refused_at_the_colour")
- *An explicit `null` or an empty list for a field the mark does not take is accepted,* such as
  `"x2": null` on a line: it draws what leaving the field out draws.
- *A field of another mark is refused without the list of the fields the mark takes,* and a
  misspelt field is refused where the spec is read, as serde's "unknown field".
  #example("../docs_zink/zink_spec/marks.rs", "a_misspelt_field_is_refused_where_the_args_are_read")
- *Every channel is Polars' `Expr`, the same field in every mark;* the mark's row says whether
  it is required.
- *An integer, of a column or a literal, draws as the same float would:* a layer is read by a
  plain derive with no tag and no `flatten`, so serde never buffers Polars' i128.
  #example("../docs_zink/zink_spec/choices.rs", "integers_of_a_column_or_a_literal_draw_in_every_mark_as_the_same_floats_would")
- *The channel is `hue` and a constant colour is `colour`,* as seaborn reads them: two names,
  so that no field takes either an expression or a text. A line's or rule's width is
  `linewidth`, matplotlib's word, beside the figure's `width`.
- *An axis has a label, limits, a kind (`linear`, `log`, `symlog`, `sqrt`), a fit and a format of
  d3.* Without limits it fits `all` that is drawn on it, what is `visible` of x, or the `robust`
  values from 2 % to 98 %, as seaborn's `robust`. Without a label it is named after the first
  column on it.
  #example("../docs_zink/zink_spec/choices.rs", "a_robust_axis_spans_the_values_from_2_to_98_percent_as_seaborns_robust")
- *An end of `limits` is a number or an expression of one value a figure,* worked out for each
  figure as `title` is: `"limits": [0, {"Column": "ceiling"}]` draws each case up to its own
  ceiling. Where a read end is null, or the ends of a figure do not rise or start a log axis at
  0, that axis of that figure fits what is drawn, as if `limits` were left out, as matplotlib's
  `set_ylim(None)` does; a list (in groups, take one, such as with `max()`) or a text is refused by
  `plan`. An integer reads as the same float.
  #example("../docs_zink/zink_spec/limits.rs", "a_limit_read_from_the_row_is_worked_out_for_each_figure")
  #example("../docs_zink/zink_spec/limits.rs", "a_null_or_falling_limit_read_for_one_figure_fits_that_axis_in_that_figure")
  #example("../docs_zink/zink_spec/limits.rs", "integer_limits_draw_as_the_same_floats_and_a_number_stays_a_number")
  #example("../docs_zink/zink_spec/limits.rs", "each_refusal_of_a_limit_read_from_the_row_is_at_its_end")
- *A rect without `y` and `y2` spans the whole height, and without `x` and `x2` the whole width;*
  its ends enter the fitting of their own axis only. One end without the other is refused, and so
  is a tip on such a span, which Zink does not read.
  #example("../docs_zink/zink_spec/spans.rs", "a_rect_without_y_spans_the_whole_height_and_enters_only_the_fitting_of_x")
- *A `rule_y` from `x` to `x2`, or a `rule_x` from `y` to `y2`, runs along a part of the plot,* and
  its two ends enter the fitting of that other axis, as Zink's rule has it.
  #example("../docs_zink/zink_spec/spans.rs", "a_rule_from_x_to_x2_runs_along_part_of_the_plot_and_its_ends_enter_the_fitting_of_x")
- *An `opacity` fades a line, the dots, a rect or a rule;* beside a `hue` the legend repeats it.
  #example("../docs_zink/zink_spec/spans.rs", "an_opacity_beside_a_hue_fades_the_marks_and_the_legend_repeats_it")
  #example("../docs_zink/zink_spec/own.rs", "a_rule_fades_by_its_opacity")
- *`valid` refuses what cannot be drawn, at its field:* a size of 0 or less, no layer, a `colour`
  or a colour of `colours` CSS cannot read, an opacity out of 0 to 1, an end without its other, a
  rect of neither pair, limits that do not rise or a log axis from 0, and a format d3 cannot
  read. `colour_axis` has no `fit`: it spans every number of the frame. A value of the wrong kind
  is refused where the spec is read, by serde, which names no place.
  #example("../docs_zink/zink_spec/args.rs", "each_refusal_of_the_args_is_at_its_field")
  #example("../docs_zink/zink_spec/args.rs", "a_value_of_the_wrong_kind_is_refused_where_the_spec_is_read_at_no_place")
- *The schema says the group each field stands in, and that `height` stands beside `width`,*
  for a form that is made of the schema, as polaroid's editor makes one. Beside a field, under
  the keyword `x-form`, `group` is the word the field stands under and `beside` puts it on the
  line of the field before it. A figure's fields stand under Panels, Axes, Colours and Picture,
  a layer's under Position, Split and Look; `figures`, `layers`, `title`, and a layer's `mark`
  and `tip` stand under none. The keyword changes nothing of what a spec may hold or of a
  picture, and a reader that does not know it passes it over.
  #example("../docs_zink/zink_spec/args.rs", "the_schema_says_the_group_each_field_stands_in_and_that_height_stands_beside_width")
- *The figure's own fields have these values.* `palette` colours the values of a hue of text:
  `tab10` if left out, `colorblind`, `deep`, `muted`, `pastel`, `bright` or `dark`. `ramp` colours
  a hue of numbers: `viridis` if left out, `magma`, `inferno` or `plasma`. `legend` places the
  legend: `auto` if left out, which puts it at the right when it has two entries or more, or
  `right`, `below`, `top_left`, `top_right`, `bottom_left`, `bottom_right` or `none`. `theme` is a
  style of seaborn's: `ticks` if left out, `white`, `white_grid`, `dark` or `dark_grid`. `width`
  and `height` are 640 and 480 pixels of the figure if left out, and `format` is `png` if left
  out, or `svg`.

== The rows of the figures

In `"row"` the plot evaluates each channel as `with_columns` does, so a row keeps all its columns.
In `{"by": [...]}` it evaluates each as `group_by(...).agg(...)` does, so a channel is the list of
the group's values, or one value if it aggregates. Each channel becomes a column named as Polars
names it. A channel may not take the name of a key of `by`, so a title of the key is written with
an `alias`: `agg` would give the key's column twice, which Polars refuses as a duplicate, so a
tip that shows the key under the cursor is written with an `alias` too.

The keys of a hue or a facet add no column. A hue or a facet needs the values of its key over the
whole frame, so that a value keeps its colour and its panel in every figure; these travel inside
`plot` itself until each row is drawn: before the map, `plot` is a struct of the row's number and
of each key, which the picture then replaces. A key of text keeps its values in the order they
first come in the figures, so in groups they come group by group; the hue of a ramp keeps only
its least and its greatest number. Polars works out both, from one definition of the keys, for
`plan` and for `draw`.

#example("../docs_zink/zink_spec/columns.rs", "a_figure_for_each_group_has_its_keys_and_a_list_of_each_channel")

In `"row"` a channel that computes becomes a column named as Polars names it, and whatever reads
the plan's rows reads that column: a channel such as `y * 2` replaces the column `y` there, and an
`alias` gives it a column of its own.

#example("../docs_zink/zink_spec/columns.rs", "in_row_a_channel_that_computes_replaces_its_column_and_an_alias_gives_it_its_own")

*The rule of depth.* In one figure a channel is one value, a list, or a list of lists. The
deepest position of a layer says what is drawn: one value is one item, a list is an item each,
and a list of lists is a series each, so that each list of a group is a line of its own. A
channel less deep repeats below it, so a rect from each `x` to one `x2` is written with a
`first()`. A line takes a list or deeper; a channel deeper than the layer's positions is refused,
as is a title of more than one value. Of the deepest positions, the mark's own comes first and the
others follow its lists, so a `rule_y`'s `x` and `x2` of other lengths than its `y` are refused.

#example("../docs_zink/zink_spec/columns.rs", "a_line_runs_through_a_list_and_a_key_is_no_deeper_than_the_positions")
#example("../docs_zink/zink_spec/marks.rs", "a_rule_y_follows_the_lists_of_its_own_y_and_refuses_ends_of_other_lengths")

- *A `series` splits a line without colouring it,* as `hue` splits it in colours with a
  legend: on long rows, one per point, a line runs for each value with no `group_by` above.
  #example("../docs_zink/zink_spec/choices.rs", "a_series_splits_a_line_on_long_rows_without_colouring_it")
- *A line joins its points in the order of the rows,* not of x, as Observable Plot does and
  seaborn does not: a `sort` above the plot orders them.

- *Each refusal of the columns is at its channel:* a column that is not there, two channels that
  give one name (the same expression twice is one column), a position that is no number.
- *A frame that has a column `plot` is refused,* and so is a channel named `plot`.

== Dots

A layer of `dots` takes a `size`, the width of each dot in pixels, and draws each dot as a
marker: one `marker` for every dot (`circle`, `cross`, `diamond`, `square`, `star`, `triangle`,
`wye`, `plus`, `times`, d3's names), or one for each value of a `shape` channel, in the order of
d3's seven filled symbols from the circle. A value keeps its marker in every figure, as a value
of a `hue` keeps its colour; a `marker` beside a `shape` is refused. `fillstyle` `"none"` draws
the outline of each marker alone, as matplotlib's `fillstyle`.

#example("../docs_zink/zink_spec/dots.rs", "a_shape_gives_each_value_a_marker_it_keeps_in_every_figure")

- *A `hue` of numbers colours dots and lines along the `ramp`,* as it colours cells: over
  `colour_axis.limits`, else over the numbers of the whole frame, with one colour bar. Dots
  take each its own colour; a line is drawn for each number, each in its colour, as seaborn's
  `lineplot` draws a hue of numbers. A dot whose number is null is not drawn, and a line of a
  null number is drawn in the theme's grey, as Zink draws a colour it cannot find. A `rect`
  refuses a hue of numbers.
  #example("../docs_zink/zink_spec/dots.rs", "a_hue_of_numbers_colours_dots_and_lines_along_the_ramp_of_the_whole_frame")
  #example("../docs_zink/zink_spec/dots.rs", "a_dot_of_a_null_number_is_not_drawn_and_a_line_of_one_is_drawn_in_the_themes_grey")
- *The markers have no legend:* Zink's legends are of colours. Where `hue` and `shape`
  are one column, the legend of the hue shows each value's marker; where they are two, it shows
  plain dots, since its values are drawn in every marker.
  #example("../docs_zink/zink_spec/dots.rs", "where_hue_and_shape_are_one_column_the_legend_shows_each_values_marker")
  #example("../docs_zink/zink_spec/dots.rs", "a_hue_beside_the_markers_of_another_column_shows_plain_dots_in_its_legend")
- *Refused, each at its field:* a `size` of 0 or less, a `marker` beside a `shape`, and a hue of
  numbers on a `rect`.
  #example("../docs_zink/zink_spec/dots.rs", "each_refusal_of_a_dot_is_at_its_field")

#figure(image("zink_spec/pictures/runs.svg", width: 85%), caption: [`runs`: a spectrum at each of
  five speeds, coloured by speed along the ramp, the peaks as hollow markers by sensor])

== Names on x

An `x` of texts, categories or booleans on `dots`, a `bar` or a `rule_x` stands each name at an
even place, with the names as ticks, in the order they first come in the frame, the same in every
figure and panel, as seaborn places a categorical axis; a `sort` above the plot orders them. The places are Zink's band scale with matplotlib's
bar width, 0.8 of each step, and a dot or a rule stands at the middle of its name. One scale
holds the names of every layer and panel that shares it.

#example("../docs_zink/zink_spec/names.rs", "names_on_x_stand_at_even_places_in_the_order_they_first_come_with_their_names_as_ticks")
#example("../docs_zink/zink_spec/names.rs", "a_rule_x_stands_at_the_middle_of_its_name")
#example("../docs_zink/zink_spec/names.rs", "names_keep_one_order_in_every_figure_of_the_frame")

- *A null name, or a null `x_group`, is an item not drawn:* it gets no tick, and a null group
  no label.
  #example("../docs_zink/zink_spec/names.rs", "a_null_name_or_group_is_an_item_not_drawn_and_gets_no_tick")
- *A date or a time is no position,* neither a number nor a name: it is refused at its `x`, or
  at any other position of any mark, since the plot has no time axis.
  #example("../docs_zink/zink_spec/names.rs", "a_date_on_x_is_no_position_and_is_refused_at_x")

- *`dodge` sets the values of a `hue` beside each other at each name,* as seaborn's `dodge`:
  each value takes its slot of the name's place, in the order of the hue's values.
  #example("../docs_zink/zink_spec/names.rs", "dodge_sets_the_values_of_a_hue_beside_each_other_at_each_name")
- *`x_group` labels the names in groups under the axis,* once under each run of neighbouring
  names of one group, with a line under the run, as Zink's `axis::bottom(..).group(..)` draws
  them. A name is its group and its text together, so `left` under `axle 1` and `left` under
  `axle 2` are two places; a layer without `x_group` stands its names apart from grouped ones.
  The groups stand in the order they first come in the frame, and inside each group the names
  stand in the order their texts first come in the frame, so a text keeps its place in every
  group.
  #example("../docs_zink/zink_spec/names.rs", "group_labels_stand_once_under_each_run_of_names_and_a_name_may_repeat_in_another")
  #example("../docs_zink/zink_spec/names.rs", "inside_each_group_the_names_stand_in_the_order_their_texts_first_come_in_the_frame")
- *Refused, each at its field:* names on the `x` of another mark, `dodge` without a `hue`,
  `dodge` or `x_group` beside an `x` of numbers (bars dodge there too), and `dodge` beside a `hue`
  of numbers; an `x_group` beside a hue of numbers is drawn. As the row draws, an axis
  of names with `limits`, `scale`, `fit` or `format`, and an `x` of numbers on an axis another
  layer puts names on.
  #example("../docs_zink/zink_spec/names.rs", "each_refusal_of_names_on_x_is_at_its_field")
  #example("../docs_zink/zink_spec/names.rs", "a_group_label_beside_a_hue_of_numbers_is_drawn")

#figure(image("zink_spec/pictures/board.svg", width: 85%), caption: [`board`: the damage of each
  wheel of three axles in three runs, dodged by run, the wheels grouped by axle, a limit across])

== Bars

A `bar` rises from 0 to `y` at each `x`, as matplotlib's `bar`: at a name, across 0.8 of its
place, or at a number, 0.8 of the smallest gap between the layer's numbers on its x scale wide,
one width for every value of its hue; the facets of a panel that share their x share that width,
and a facet of its own x has its own. Its axis holds 0, so the bars stand on it. A `hue` of text
colours the bars with a legend, and the bars of its values stand beside each other at each `x`,
as seaborn's `barplot` dodges them by default; `x_group` labels the names in groups. A bar computes nothing: a count or a mean is worked out above the plot, and
a histogram's bins too.

#example("../docs_zink/zink_spec/bars.rs", "a_bar_rises_from_0_to_y_at_each_name_or_number_and_its_axis_holds_0")
#example("../docs_zink/zink_spec/bars.rs", "bars_of_the_values_of_a_hue_stand_beside_each_other_and_dodge_false_is_refused")
#example("../docs_zink/zink_spec/bars.rs", "bars_at_numbers_take_one_width_whatever_their_hue")
#example("../docs_zink/zink_spec/bars.rs", "bars_at_numbers_take_one_width_on_each_x_scale")

- *`dodge: false` beside a hue on bars is refused:* the bars would hide each other, and stacking
  them is not built.
- *A bar on a log y axis is refused at its `scale`,* since a log axis does not hold 0; `limits`
  that leave out 0 cut the bars at the edge of the plot, as matplotlib does.
  #example("../docs_zink/zink_spec/bars.rs", "a_bar_on_a_log_axis_is_refused_at_its_scale")

- *A bar takes no `colour` and no `opacity`:* Zink's bar is filled in a colour of the theme or
  of a palette's key alone. It refuses a hue of numbers.
  #example("../docs_zink/zink_spec/bars.rs", "a_bar_refuses_a_hue_of_numbers")

#figure(image("zink_spec/pictures/faults.svg", width: 85%), caption: [`faults`: the faults found on
  each component in three weeks, dodged by week, the components grouped])

== Segments

A `segment` draws a straight line from (`x`, `y`) to (`x2`, `y2`) at each item, both ends
required, and both enter the fitting of their axes; it is drawn as a line of two points, so it
takes a line's `colour`, `opacity`, `linewidth` and `dash`, and its tip says the item's tip
channels at both ends. A `hue` of text colours it with a legend, and a hue of numbers along the
ramp, each segment in the colour of its own number, so earlier rows as data draw a trail.

#example("../docs_zink/zink_spec/segments.rs", "a_segment_runs_from_x_y_to_x2_y2_and_both_ends_enter_the_fitting")
#example("../docs_zink/zink_spec/segments.rs", "a_segment_takes_both_ends")

- *A segment has no arrow head:* Zink has no head at the end of a line, so the layer has
  no field for it.

#figure(image("zink_spec/pictures/trails.svg", width: 80%), caption: [`trails`: the moves of three
  wheels over four runs, a segment each coloured by its run, a dot where it ends])

== The pictures

Each row is drawn alone, inside Polars, as an elementwise map from the row's channels to its
picture: a PNG of two pixels to each of the figure, or an SVG's text as bytes. A row that cannot
be drawn fails the collect, and the text of Polars' error names the row and the channel, since
an error only crosses Polars as text. A panic while drawing is caught and named the same way; no
test pins it, since no input found makes Zink panic.

#example("../docs_zink/zink_spec/plan.rs", "a_row_that_cannot_be_drawn_fails_the_collect_with_its_row_and_its_channel")

- *Rows without their pictures draw none:* Polars leaves the map out of a plan that drops
  `plot`, so a program can ask for the rows alone.
- *`draw` returns the figure of each row,* given the plot, the columns of its input and the rows
  without pictures, working out the keys once; the tests read it through Zink's own readers, as
  a program that shows the figure does.
  #example("../docs_zink/zink_spec/figures.rs", "a_point_says_its_tip_channels_under_the_cursor")
- *`picture` returns the bytes of one row's picture by the code `plan` runs for each row,* so a
  preview of one row and a collect of all share every line from a read row to its bytes. It
  works out the keys over
  every row it is given, so the one picture keeps the colours, panels and legends of the whole
  frame; given that row alone it would not. A row that cannot be drawn is refused at its channel,
  and the other rows draw. A row past the last is refused, and a panic anywhere in `picture` is
  refused with its text, so a caller needs no guard of its own.
  #example("../docs_zink/zink_spec/picture.rs", "the_picture_of_a_row_is_the_bytes_the_plan_puts_in_its_column", "the_picture_of_one_row_keeps_the_colours_and_panels_of_the_whole_frame", "a_row_that_cannot_be_drawn_is_refused_at_its_channel_and_the_others_draw")
- *A `view` draws of each axis the part it names of what the whole figure gives it:* along an
  axis its start in the whole figure is 0 and its end 1, so `x: [0.25, 0.75]` draws the
  middle half of every horizontal axis of numbers, in every panel alike. The whole figure is
  fitted first and its scales are then held at the part, so a part is told along the axis and
  not along its numbers, a log axis too, and an axis the view leaves out is drawn as the plot
  fits it. A program that shows a picture and lets a person zoom sets it; it knows no scale
  for that. An axis of names is drawn whole in any view, that of cells too, and a view that does
  not rise is refused at its place.
  #example("../docs_zink/zink_spec/view.rs", "a_view_draws_of_each_axis_the_part_it_names_of_what_the_whole_figure_gives_it", "a_part_of_a_log_axis_is_told_along_the_axis_not_along_its_numbers", "an_axis_of_names_is_drawn_whole_in_any_view", "a_view_that_does_not_rise_is_refused_at_its_place")
- *A plot with `hover` adds a column `hover` beside `plot`:* for each picture the JSON of where
  the plot area of each panel is, as its left, top, right and bottom, and of each point drawn
  inside one with what it says. Every place runs from 0 to 1 along the width and the height of
  the picture, so it holds for the PNG of two pixels to each as for the SVG. The points are
  those Zink's figure reports for hit testing, one to a pixel of the figure, and a point says
  the column and the value of each of its positions and then of each `tip`; without `hover` a
  point says its tips alone. Both columns come of one drawing of the row. A frame that has a
  column `hover` already is refused where the plot adds one.
  #example("../docs_zink/zink_spec/view.rs", "a_plot_that_asks_adds_a_column_of_where_its_panels_and_points_are_and_what_each_says", "a_frame_with_a_column_hover_is_refused_only_where_the_plot_adds_one")
- *A number under the cursor is said to six digits,* and its whole part is never cut: `0.386943`,
  and `12345679` of 12345678.5.
  #example("../docs_zink/zink_spec/view.rs", "a_number_under_the_cursor_is_said_to_six_digits")
- *Measured once* (test profile, this machine, 2026-12-08): over 100,000 rows in 200 figures of
  a line of 500 points with a hue of five sensors, as PNG at 600 by 400, the picture of one figure
  took about 16 ms, and 15 ms when given that figure's row alone; working out the keys over all
  200 rows is so about a tenth of a picture, and `picture` stays a function, with no holder made
  once per rows.
- *What a picture leaves out, it leaves out in silence:* a log axis drops 0 and the negatives as
  if they were not there, a null in `x` or `y` is a gap in a line and a dot not drawn, while the
  other axis still fits to it.
  #example("../docs_zink/zink_spec/choices.rs", "a_log_axis_leaves_out_zeros_and_negatives_as_if_they_were_not_there")
- *A key of more values than the palette has colours reuses them,* from the first again; a null
  key is written as the text `null`, so a null and the text `null` are one key.

The example plots, each its first figure, are stored as SVG files in `docs_zink/zink_spec/pictures`
and compared byte for byte. A missing picture fails its test; `ZINK_SPEC_PICTURES=1` writes
them all again, on purpose, when Zink draws differently.

#figure(image("zink_spec/pictures/peak.svg", width: 85%), caption: [`peak`: two spectra for each case,
  coloured by curve, the window shaded and the order marked])
#figure(image("zink_spec/pictures/trips.svg", width: 85%), caption: [`trips`: a line for each snippet,
  green where it passes, shaded behind])
#figure(image("zink_spec/pictures/scatter.svg", width: 70%), caption: [`scatter`: dots coloured by
  kind, with a dashed rule across at 5])
#figure(image("zink_spec/pictures/ceilings.svg", width: 55%), caption: [`ceilings`: a spectrum a
  case, its y from 0 to the `ceiling` its row gives; the quiet case is shown])
#figure(image("zink_spec/pictures/hills.svg", width: 60%), caption: [`hills`: a spectrum a case and
  its hill shaded where it has one; the first case has none, so its legend lists no hill])

== Panels and cells

`facet` draws a panel for each of its values side by side, and `facet_rows` a row of panels for
each of its values; the panels share their axes unless `sharex` or `sharey` says otherwise (the
table in "Panels of different layers"), so only the outer ones are labelled, and each is titled as
seaborn titles it, `case = braking`. `sharex` and `sharey` are seaborn's and matplotlib's: for a
facet they are true if left out, and false fits each panel's x or y to its own rows, by the axis'
rule. A facet key keeps its panel in every figure, as a colour keeps its
colour: a value a figure lacks leaves its panel in place and empty.

#example("../docs_zink/zink_spec/facets.rs", "a_value_missing_from_a_figure_leaves_its_panel_in_place_and_empty")

- *`col_wrap` lays the facets of `facet` in rows of that count,* as seaborn's `col_wrap`, so seven
  cases need not stand side by side: `{"facet": {"Column": "case"}, "col_wrap": 4}`. Each facet
  is titled `key = value`, the cells after the last value stay empty, and a facet over an empty
  cell keeps its x tick labels. In a panel of `panels` it splits the panel's column into the
  count and its row into the rows it needs, and the panels beside are drawn down them. It is
  refused without a `facet`, beside `facet_rows`, at 0, and at the top level beside `panels`;
  two wrapped panels of one row that wrap into different counts of rows are refused at the later
  `col_wrap` as the figure draws.
  #example("../docs_zink/zink_spec/wrap.rs", "col_wrap_lays_seven_facets_in_rows_of_three_each_titled_and_leaves_the_rest_empty")
  #example("../docs_zink/zink_spec/wrap.rs", "a_wrap_wider_than_the_values_is_one_row_as_without_it")
  #example("../docs_zink/zink_spec/wrap.rs", "a_wrapped_facet_in_a_panel_splits_its_row_too_and_the_panel_beside_is_drawn_down_it")
  #example("../docs_zink/zink_spec/wrap.rs", "each_refusal_of_col_wrap_is_at_its_field")

- *A facet key follows the rule of depth:* at the depth of a layer's positions it puts each item
  in its panel, so a frame of one row per case, method and point draws a line per method in a
  panel per case with no `group_by` above the plot. A layer less deep, such as a rule at one
  value, is drawn in every panel; a rule at a value of each panel is a rule at the facet's
  depth, one value for each of its values. A facet deeper than every layer is refused.
  #example("../docs_zink/zink_spec/facets.rs", "on_long_rows_a_line_runs_for_each_colour_in_each_panel_with_no_group_by_above")
- *`cells` fills a cell of an even grid at each point,* coloured along `ramp` (`viridis`,
  `magma`, `inferno`, `plasma`) by a `hue` of numbers. A value off the steps of its axis is
  refused as the row draws, and so are two rows at one cell, at `x`, in a text that names the cell
  by its names or numbers; a cell without a row is empty. The ramp spans `colour_axis.limits`, else the numbers of the whole
  frame, so a colour means one number in every figure; its colour bar takes the axis' label, kind
  and format.
  #example("../docs_zink/zink_spec/cells.rs", "the_colours_of_every_figure_span_the_numbers_of_the_whole_frame")
  #example("../docs_zink/zink_spec/cells.rs", "two_rows_at_one_cell_are_refused_as_the_row_draws_naming_the_cell")
- *A log `colour_axis` leaves out a cell at 0 or below, and a null position its cell,* as if
  the row were not there.
  #example("../docs_zink/zink_spec/cells.rs", "a_log_colour_axis_leaves_out_a_cell_at_0_or_below_as_if_it_were_null")
- *An axis not shared is fitted for each panel alone, as the shared one is fitted for all,* by
  its `fit` and `scale`, also under bars at numbers; `limits` hold in every panel. Each panel
  draws its tick labels, and the row or column keeps one axis title, as matplotlib's: Zink joins
  the equal titles of neighbours whatever their scales. Spans and rules over the whole height or
  width cover each panel and enter only the fitting of their own axis.
  #example("../docs_zink/zink_spec/share.rs", "an_axis_not_shared_fits_each_panel_to_its_own_rows_under_one_title")
  #example("../docs_zink/zink_spec/share.rs", "an_axis_not_shared_is_fitted_for_each_panel_alone_also_for_bars_at_numbers")
  #example("../docs_zink/zink_spec/share.rs", "limits_hold_in_every_panel_of_own_axes")
  #example("../docs_zink/zink_spec/share.rs", "a_rect_over_the_whole_height_spans_each_panel_and_leaves_its_own_y_to_its_rows")
  #example("../docs_zink/zink_spec/share.rs", "rules_over_the_whole_height_or_width_cross_each_panel_on_its_own_scale")
- *Left out or true, and false where nothing is shared, draw the same picture,* to the byte:
  with one panel there is nothing to share, and seaborn takes the fields there too; the `panels`
  have their own axes when the fields are left out, so false says what is drawn there.
  #example("../docs_zink/zink_spec/share.rs", "sharing_left_out_true_or_false_where_nothing_is_shared_draws_the_same_bytes")
- *A panel without rows under its own axes is drawn empty from 0 to 1,* as Zink draws a scale
  with nothing to fit.
  #example("../docs_zink/zink_spec/share.rs", "a_panel_without_rows_under_own_axes_is_drawn_empty_from_0_to_1")
- *Cells under own axes lie on the positions of their own panel,* since the even grid is judged
  for each panel's own rows already and the scale only follows it; the ramp and its colour bar
  stay one for the figure, as the colours of a `hue` do.
  #example("../docs_zink/zink_spec/share.rs", "cells_under_own_axes_lie_on_the_positions_of_their_own_panel_under_one_colour_bar")
- *A grid is the product of its distinct x and y values,* not of the rows: a fine or sparse even
  grid, such as milliseconds over a long time, takes memory for every cell it could have.
- *A hue of numbers is for dots, lines, segments and cells.*
- *Names on an axis of cells stand at their ranks,* 0 for the first name as it first comes, 1
  for the next, the names written as the ticks: Zink's image takes numbers only, so the cells
  take the names of the axis of names at their ranks rather than its band. Names on y count up
  from the bottom. Cells and another mark with names on one x are refused, since the one stands
  them at ranks and the other at even places.
  #example("../docs_zink/zink_spec/ranked.rs", "cells_of_names_stand_at_their_ranks_with_the_names_as_ticks")
  #example("../docs_zink/zink_spec/ranked.rs", "names_on_y_count_up_from_the_bottom")
  #example("../docs_zink/zink_spec/ranked.rs", "cells_and_other_marks_of_names_on_one_x_are_refused")
- *Each cell is one rank wide,* and a name without a cell in a facet or figure leaves its place
  empty. A number on an axis of ranked names, as a `rule_x` beside cells of names, is refused at
  its channel, since it would read as a rank.
  #example("../docs_zink/zink_spec/ranked.rs", "cells_of_names_in_a_facet_without_a_middle_name_stay_one_rank_wide")
  #example("../docs_zink/zink_spec/ranked.rs", "a_number_on_an_axis_of_ranked_names_is_refused_at_its_channel")

#figure(image("zink_spec/pictures/wear.svg", width: 75%), caption: [`wear`: the wear of five
  components in four cases, as cells, both axes of names])

#figure(image("zink_spec/pictures/wrapped.svg", width: 95%), caption: [`wrapped`: seven cases, four
  facets to a row with `col_wrap`])
#figure(image("zink_spec/pictures/speeds.svg", width: 95%), caption: [`speeds`: long rows, a panel for
  each case and a line for each method, a dashed rule at the starting speed in each panel])
#figure(image("zink_spec/pictures/heat.svg", width: 70%), caption: [`heat`: the low orders of four
  cases as cells, a figure for each method and the first shown; the ranks 1 to 4 are braking,
  cruising, starting and stopping])
#figure(
  grid(columns: 2, gutter: 1em,
    image("zink_spec/pictures/bearings-shared.svg"), image("zink_spec/pictures/bearings-own.svg")),
  caption: [`bearings`: a new and a worn bearing on one y, left, and with `sharey` false, right,
    where the new one's rise shows])

== Panels of different layers

`panels` draws a figure of several panels, each with layers of its own: a list of rows, each a
list of panels, each panel `{"layers", "x_axis", "y_axis", "facet", "facet_rows", "sharex",
"sharey"}` as the top level writes them for one panel; `null` leaves a cell empty. It is
matplotlib's `subplots` with each `ax` written in place. The top-level `layers`, `x_axis`,
`y_axis`, `facet`, `facet_rows`, `sharex` and `sharey` are the grid of one cell, and the plot is
drawn the same way in both forms. Unless `sharex` or `sharey` says otherwise, each panel fits
its own x and y and labels them from its own columns, and keeps its own axis titles when they
read alike, as matplotlib's `subplots` without `sharex`.

`sharex` and `sharey` take matplotlib's four values. In a panel, and at the top level without
`panels`, they speak of the panel's facets; at the top level beside `panels`, of the panels.
A facet's scale follows both: the top-level field says which panels share, the panel's field
which of its facets. In a panel without a facet they speak of nothing and are refused.

#table(
  columns: 3,
  [*value*], [*in a panel: its facets*], [*beside `panels`: the panels*],
  [`true`], [one scale for every facet; left out], [one scale for every panel],
  [`false`], [a scale for each facet], [a scale for each panel; left out],
  [`"row"`], [one scale for each row of facets], [one scale for each row],
  [`"col"`], [one scale for each column of facets], [one scale for each column],
)

A shared scale is fitted over the rows of every panel that shares it, by the rule one panel is
fitted by, so cells and a margin beside them line up. An axis whose scale a panel further out
on its side also shows is inner: Zink leaves out its tick labels, and its title unless a
person wrote it in `label`, as matplotlib draws a label set on a shared axis; a title taken from
the layers is left to the outer panel. Inner is judged by the panels, not by the grid's edge: a
panel over a `null` cell keeps its tick labels. Panels that share nothing keep their own titles,
and only facets join the equal titles of neighbours, also the facets of two faceted panels.

#example("../docs_zink/zink_spec/between.rs", "col_and_row_share_a_scale_for_each_column_or_row_and_an_inner_axis_leaves_out_its_ticks")
#example("../docs_zink/zink_spec/between.rs", "true_shares_one_scale_fitted_over_every_panel_whichever_comes_first")
#example("../docs_zink/zink_spec/between.rs", "a_shared_robust_or_log_scale_is_fitted_over_the_rows_of_both_panels_by_its_rule")
#example("../docs_zink/zink_spec/between.rs", "a_written_label_on_an_inner_shared_axis_is_drawn_and_a_taken_one_left_out")
#example("../docs_zink/zink_spec/between.rs", "row_and_col_share_a_scale_for_each_row_or_column_of_facets")
#example("../docs_zink/zink_spec/between.rs", "a_null_cell_a_lone_panel_and_a_grid_of_one_draw_clean_under_every_sharing")

#example("../docs_zink/zink_spec/panels.rs", "each_panel_fits_its_own_axes_and_labels_them_with_its_own_columns")
#example("../docs_zink/zink_spec/panels.rs", "one_panel_in_panels_draws_as_the_top_level_layers_do")
#example("../docs_zink/zink_spec/panels.rs", "two_panels_with_equal_axis_titles_each_draw_their_own")

- *A facet in a panel splits its column of `panels`* into a column for each value, and
  `facet_rows` its row into a row for each value; every other panel of that column (row) is
  drawn across the split, so its plot area runs from the first facet's edge to the last's. No
  span is written: the split is the span. A facet's values are those of the whole frame, so the
  grid is the same in every figure. Only the panel's own layers are split by its facet and
  checked against it; a facet deeper than every layer of its panel is refused at its place. Its
  top facets are titled `key = value`. Equal axis titles of facets are one title, across the
  facets of one panel and across faceted panels side by side or stacked; an unfaceted panel
  keeps its own.
  #example("../docs_zink/zink_spec/split.rs", "a_facet_in_a_panel_splits_its_column_and_the_panel_below_is_drawn_across_it")
  #example("../docs_zink/zink_spec/split.rs", "facet_rows_in_a_panel_splits_its_row_and_the_panel_beside_is_drawn_down_it")
  #example("../docs_zink/zink_spec/split.rs", "a_layer_of_another_panel_is_not_split_or_refused_by_a_facet")
  #example("../docs_zink/zink_spec/split.rs", "the_facets_of_a_panel_share_their_axes_unless_its_sharex_or_sharey_says_otherwise")
  #example("../docs_zink/zink_spec/split.rs", "two_panels_faceted_alike_in_one_column_line_up_facet_by_facet")
  #example("../docs_zink/zink_spec/split.rs", "the_facet_titles_stand_over_their_panel_and_faceted_panels_join_their_equal_axis_titles")
  #example("../docs_zink/zink_spec/split.rs", "no_two_panels_overlap_in_any_grid_of_facets_and_nulls")
- *A facet in a panel is refused where the grid cannot draw it:* two panels of one column (row)
  split into different counts, at the later panel's `facet` as the figure draws, since Zink
  has one grid of tracks; a top-level `sharex` (`sharey`) that joins a panel drawn across a
  split with the facets of that split, since one scale cannot line up under several; and facets
  with their own scale on an axis their panel shares with another panel. A panel's `sharex`
  or `sharey` without a facet in it is refused at the field.
  #example("../docs_zink/zink_spec/split.rs", "each_refusal_of_a_facet_in_a_panel_is_at_its_field")
- *`height_ratios` and `width_ratios` split the plot areas* as matplotlib's do, a number above 0
  for each row or for each column of the widest row. A `null` cell keeps its share, empty, and
  a facet splits its share evenly.
  #example("../docs_zink/zink_spec/panels.rs", "height_ratios_and_width_ratios_split_the_plot_areas_as_matplotlib_does")
  #example("../docs_zink/zink_spec/panels.rs", "a_null_leaves_its_cell_empty_and_keeps_its_share_of_the_grid")
  #example("../docs_zink/zink_spec/split.rs", "ratios_count_panels_and_a_facet_splits_its_share_evenly")
- *A panel may have a `title` and a `colour_axis` of its own.* The title is one value a figure,
  read from the row as the figure's `title` is; a faceted panel is titled by its facets, so a
  `title` beside its `facet` is refused. A panel's `colour_axis` gives the hues of numbers in its
  layers their own ramp, ends, kind and colour bar; the other panels keep the top-level one. The
  ramp's ends are still those of the whole frame, the least above 0 for a log axis. Its bar is
  titled by its `label`, else by the panel's `title`, else by the hue's column.
  #example("../docs_zink/zink_spec/own.rs", "a_panel_is_titled_by_its_own_title_read_from_the_row")
  #example("../docs_zink/zink_spec/own.rs", "a_panel_with_its_own_colour_axis_draws_its_own_ramp_and_bar")
  #example("../docs_zink/zink_spec/own.rs", "each_refusal_of_a_panels_title_or_colour_axis_is_at_its_field")
- *What is not a panel's stays the figure's:* `figures`, the colours, the legend, the
  theme, the size and the format. A value of a `hue` has one colour and one legend over all
  panels, and a legend in a corner sits in the first panel whose layers have its `hue`, in its
  first facet.
  #example("../docs_zink/zink_spec/panels.rs", "a_hue_in_two_panels_has_one_colour_a_value_and_one_legend")
  #example("../docs_zink/zink_spec/panels.rs", "an_inset_legend_sits_in_the_first_panel_whose_layers_have_its_hue")
  #example("../docs_zink/zink_spec/split.rs", "an_inset_legend_sits_in_the_first_facet_of_the_first_panel_with_its_hue")
- *A panel is one frame's,* as every layer is: data of two frames is joined above the plot.
- *Panels that share a scale agree on what makes it,* its `scale`, `limits` and `fit`; a
  difference is refused at the later panel's axis, naming the axis it differs from. Each keeps
  its own label and format, and panels that share nothing may differ in all.
  #example("../docs_zink/zink_spec/between.rs", "panels_that_share_a_scale_and_differ_on_it_are_refused_at_the_later_axis")
- *Refused, each at its field:* `layers` or an axis at the top level beside `panels`; `facet`
  and `facet_rows` beside `panels`, which go into the panel they split; a row shorter than the
  widest, which could mean empty cells or a panel across; a grid without a panel; ratios
  without `panels`, of another count, or not above 0; and in a panel a field it does not have,
  such as `legend`.
  #example("../docs_zink/zink_spec/panels.rs", "each_refusal_of_panels_is_at_its_field")

#figure(image("zink_spec/pictures/sparkline.svg", width: 85%), caption: [`sparkline`: a spectrum on a
  log axis, the bearing's order ruled, over the speed it was measured at, in rows of 2 to 1])
#figure(image("zink_spec/pictures/axles.svg", width: 95%), caption: [`axles`: a spectrum of each
  axle side by side, a facet in the top panel, over the speed they were measured at, drawn
  across the three; the facets share their axes, so the y tick labels show on the first only])
#figure(image("zink_spec/pictures/own-ramps.svg", width: 85%), caption: [`own-ramps`: two titled
  panels of cells, the right on a `colour_axis` of its own, a square-root ramp with its own bar])
#figure(image("zink_spec/pictures/margins.svg", width: 75%), caption: [`margins`: the low orders of
  four cases as cells, each case's `level` over the orders above with `sharex` `"col"`, and its
  mean beside with `sharey` `"row"`])
