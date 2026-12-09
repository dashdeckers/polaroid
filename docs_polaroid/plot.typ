// The chapter of the plots: the block `plot` over the plot spec of Zink's, and what the block adds.
#import "figures.typ": *

= Plots <plot>

The crate `polaroid_plot` has one block, `plot`, whose args are a plot spec and which adds a
column `plot` of pictures to its frame, one picture for each figure. The spec, its rules and the
drawing are the crate `zink_spec` of Zink's, which knows nothing of polaroid: what a plot can
draw is the chapter "The plot spec" of the Zink handbook.
`polaroid_plot` is one file, the block over that crate, and uses only the core's public surface.
The binary registers it beside the built-ins, in one call of `Registry::new`.

#snip("../polaroid_plot/src/lib.rs", item("blocks"))

`blocks` is all the crate shows. An editor will use it, read the column `plot` as bytes where a
frame carries it, and draw the figure shown with `zink_spec::picture` where it asks a plot's
frame without `plot`.

- *The args of the block are the spec itself.* The block's type is a `zink_spec::Plot` and
  nothing else, read and described as that type is, so the schema of the args and its help are
  the spec's. It carries no doc comment of its own, which would put a second schema around the
  spec's.
- *A hole takes what the spec's field takes:* at a channel, at a channel or a facet of a panel,
  Polars' schema of an expression, and at an end of `limits` a number or an expression.
  #example("plot/schema.rs", "a_hole_at_a_channel_takes_the_schema_of_a_polars_expression")
  #example("plot/schema.rs", "a_hole_at_a_channel_of_a_panel_takes_the_schema_of_a_polars_expression")
  #example("plot/schema.rs", "a_hole_at_a_panels_facet_takes_the_schema_of_a_polars_expression")
  #example("plot/schema.rs", "a_hole_at_a_limit_takes_a_number_or_a_polars_expression")
- *An error of the spec is a refusal of the block, at the same place for the same reason.* What
  `zink_spec::valid` refuses of the spec alone is a fault of the stage `Args` at its pointer, and
  what `zink_spec::plan` refuses over the columns of the frame is a fault of the stage `Plan`. An
  error about no single field, such as a frame that already has a column `plot`, is a fault at
  no field.
  #example("plot/faults.rs", "a_refusal_of_the_spec_alone_is_a_fault_of_the_stage_args_at_its_pointer")
  #example("plot/faults.rs", "a_refusal_over_the_columns_is_a_fault_of_the_stage_plan_at_its_pointer")
  #example("plot/faults.rs", "a_frame_with_a_column_plot_is_a_fault_of_the_stage_plan_at_no_field")
- *The core refuses what the args cannot be read as, before the spec sees them:* a value of the
  wrong kind at its field, such as `/layers/0/opacity`, and a field the spec does not have with
  the core's "there is no field", without serde's list of spellings.
  #example("plot/faults.rs", "a_value_the_args_cannot_read_is_refused_at_its_field")
  #example("plot/faults.rs", "a_field_the_spec_does_not_have_is_refused_at_its_place")
- *A check reads no rows and draws nothing:* the column `plot` is Binary whatever the format, and
  the pictures are drawn when a run collects the rows.
- *A row that cannot be drawn fails the run,* and Polars' text names the row and the channel,
  for now, since a fault only crosses Polars as text.
  #example("plot/run.rs", "a_row_that_cannot_be_drawn_fails_the_run_with_its_row_and_its_channel")
- *The runner collects a plot's frame without `plot` and draws no picture,* kept or not (@run);
  the window then asks for the picture of the one row it shows, in the `view` a person zoomed
  to and with `hover`, the spec's two fields for a program that shows a picture (@work,
  @gui-gallery). A frame below the
  plot asked in the same collect draws every picture, and one that cannot be drawn fails that
  collect.
  #example("plot/run.rs", "the_runner_collects_a_plot_frame_without_plot_and_draws_no_picture")
  #example("plot/run.rs", "a_frame_below_the_plot_asked_beside_it_draws_its_pictures_and_fails_the_collect")

The block's tests are in `docs_polaroid/plot`: they check a file of a built-in `table` and a
`plot` with the core's `check`, and collect the rows with the streaming engine, as a run does. The
tests of the spec's own rules, and the stored pictures of the example plots, are Zink's, in
`docs_zink/zink_spec`.

== Where Zink came from

The Zink crates were rustd3 until 2026-12-09, and came into this workspace from its revision
`c9f7cb9`, which polaroid had pinned and which had added the four things the plots asked of it:
the span over the whole height or width, an opacity beside a palette's colour, a rule from one
end to another, and one title for the shared axes of facets whose scales are their own. The
stored pictures stayed the same bytes through the move. The plot spec was polaroid's until the
same day, when it became the crate `zink_spec`. Zink has a handbook of its own,
`docs_zink/handbook.typ`.
