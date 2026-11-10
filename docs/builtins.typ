// The chapter of the built-ins: the blocks polaroid ships with, and Polars' options filled.
#import "figures.typ": *

= Built-ins <builtins>

The crate `polaroid_builtins` is what polaroid ships with. Today it has blocks; later it will
also have the built-in methods of an expression. It uses only the core's public surface, as any
other library of blocks does, and it holds the built-in blocks to three rules.

- *A built-in block's args are Polars' own types, taken whole wherever Polars has one:* an
  expression is Polars' `Expr`, and options are Polars' own options type.
- *A built-in block is one call to Polars,* and refuses only what Polars cannot be asked.
- *A check reads no rows,* as for every block: the columns come from Polars' plan alone.

Each rule below is held by a test in `docs/builtins`, named after the rule. The tests that go
through `check` use the core's test block `rows`, a source of literal columns.

== The list of blocks

`blocks` returns the entry of every built-in block. *A program makes its registry of the
built-ins and its own blocks,* in one call of `Registry::new`, and a file names each block by
the name it is registered under.

#snip("../polaroid_builtins/src/blocks.rs", item("blocks"))
#example("builtins/blocks.rs", "blocks_returns_every_built_in_block_for_a_registry_beside_a_programs_own")

#{
  set par(justify: false)
  set text(size: 9pt)
  table(
    columns: (auto, auto, auto, 1fr),
    stroke: (x, y) => if y == 0 { (bottom: 0.6pt + faint) } else { (bottom: 0.3pt + faint.lighten(60%)) },
    inset: (x: 5pt, y: 4pt),
    table.header([*block*], [*inputs*], [*outputs*], [*args*]),
    [`with_columns`], [`frame`], [`frame`], [`exprs`: expressions],
    [`select`], [`frame`], [`frame`], [`exprs`: expressions],
    [`filter`], [`frame`], [`frame`], [`predicates`: expressions],
    [`group_by`], [`frame`], [`frame`], [`by`, `aggs`: expressions; `maintain_order`: a flag, off
      if left out],
    [`join`], [`left`, `right`], [`frame`], [`left_on`, `right_on`: expressions; `options`: Polars'
      `JoinArgs`],
    [`concat`], [`top`, `bottom`], [`frame`], [`options`: Polars' `UnionArgs`],
    [`concat_horizontal`], [`left`, `right`], [`frame`], [`options`: Polars' `HConcatOptions`],
  )
}

== Blocks of expressions

The four blocks of this part take lists of Polars' expressions, which the core reads as
expressions: a name of the file's `expressions` may stand in each place, and a value of its
`values` under `Literal`. None of them refuses anything in `valid`: what is wrong with an
expression is wrong with the columns, and the check finds it.

- *`with_columns` adds a column for each expression, and one with the name of a column already
  there replaces it.* Every expression reads the frame as it came in, not the columns added
  beside it.
  #example("builtins/blocks/expressions.rs", "with_columns_adds_a_column_and_one_with_a_name_already_there_replaces_it")
- *`select` keeps only the columns of its expressions, in their order.*
  #example("builtins/blocks/expressions.rs", "select_keeps_only_the_columns_of_its_expressions_in_their_order")
- *`filter` keeps the rows where every predicate is true,* and drops a row where one is false or
  null. *Each predicate sees the whole frame,* not the rows the one before kept, and *no
  predicate keeps every row,* as Python's `filter()` does.
  #example("builtins/blocks/expressions.rs", "filter_keeps_the_rows_where_every_predicate_holds", "filter_drops_a_row_where_a_predicate_is_null")
  #example("builtins/blocks/expressions.rs", "every_predicate_of_filter_sees_the_whole_frame_and_none_keeps_every_row")
- *`group_by` makes one row per group,* with the keys first and a column for each aggregation.
  The groups come in the order they first appear only when `maintain_order` is on, which is
  slower; a file may leave it out, and it is then off. *With no keys, all rows are one group.*
  #example("builtins/blocks/expressions.rs", "group_by_makes_one_row_per_group_in_the_order_they_first_appear_when_asked")
  #example("builtins/blocks/expressions.rs", "group_by_with_no_keys_makes_all_rows_one_group")
- *`group_by` with no aggregations makes the keys alone, and with neither keys nor aggregations
  it makes no columns,* as Python's Polars does for the same call: Polars turns a `group_by`
  without keys into a `select`, and a `select` of nothing keeps the count of rows and no column.
  Neither is refused.
  #example("builtins/blocks/expressions.rs", "group_by_with_no_aggs_makes_the_keys_and_with_neither_no_columns_as_python")
- *A file of these blocks checks, with the columns of every frame, and plans.* An expression in
  a file is Polars' own JSON: the literal 2 is `{"Literal": {"Dyn": {"Int": 2}}}`.
  #example("builtins/blocks.rs", "a_file_of_the_four_expression_blocks_checks_and_plans")
- *A column that is not there is a fault of the node at stage `Columns`,* found without a row.
  #example("builtins/blocks.rs", "a_column_that_is_not_there_is_a_fault_of_the_node_at_stage_columns")
- *A check reads no rows,* so a value that fails only when the rows are read, such as 1000 cast
  strictly to `UInt8`, checks without a fault and fails at the run.
  #example("builtins/blocks.rs", "a_check_reads_no_rows_so_a_value_that_fails_only_at_the_run_checks")

== Blocks of two frames

`join`, `concat` and `concat_horizontal` read two frames, and each takes Polars' own options
type whole, in `Filled` (below): a node writes only the fields it changes, or no options at all.

*A block has a fixed number of inputs,* so these take exactly two frames, as the old blocks did.
Python's `concat` takes a list of any length; here three frames are two `concat` nodes, the
second stacking a frame onto the first one's. A node with an input that is not wired is
incomplete, not faulty, as every node is.

- *`join` joins the `left` frame to the `right` frame where the keys match.* `left_on` and
  `right_on` are lists of expressions, matched by place, as in the old block; Python's `on`, for
  the same keys on both sides, is not an arg, so a file writes the keys on both sides. `options` is
  Polars' `JoinArgs`: `how`, with every join this build of Polars has (`Inner`, `Left`, `Right`,
  `Full`, `Semi`, `Anti`, `Cross`, `AsOf`), `suffix`, `validation`, `coalesce`, `nulls_equal`,
  `maintain_order` and `build_side`. *With no `how`, a join is inner,* as Polars' default is.
  #example("builtins/blocks/joins.rs", "join_matches_the_rows_whose_keys_are_equal_and_is_inner_when_how_is_left_out")
- *`build_side` reaches the plan.* It names the frame Polars builds the join's table from, which
  only the streaming engine respects; a left join with it is written
  `{"how": "Left", "build_side": "ForceRight"}`.
  #example("builtins/blocks/joins.rs", "build_side_of_a_join_reaches_the_plan")
- *A join refuses `slice`:* Polars sets it itself and stops on one given.
  #example("builtins/blocks/joins.rs", "a_join_refuses_a_slice_since_polars_sets_it_itself")
- *An as-of join is a `join` whose `how` is Polars' own `AsOf`,* so one block makes every join.
  The default `how` is `Inner`, so `AsOf` is a variant the default is not, and a file writes every
  field of `AsOfOptions` (see `Filled` below). Python's `by_left`, `by_right` and
  `allow_exact_matches` are Polars' `left_by`, `right_by` and `allow_eq`; a tolerance is Polars'
  scalar, such as `{"Float64": 1.0}`, or a length of time as text in `tolerance_str`.
  #example("builtins/blocks/joins.rs", "an_asof_join_is_a_join_whose_how_is_asof_with_every_field_written")
  #example("builtins/blocks/joins.rs", "an_asof_join_matches_each_row_to_the_one_before_it_within_a_tolerance", "an_asof_join_matches_within_the_groups_of_left_by_and_right_by")
  #example("builtins/blocks/joins.rs", "a_tolerance_of_an_asof_join_is_a_length_of_time_for_a_key_of_times")
- *A tolerance of time for a key of numbers is a fault at stage `Panic`:* Polars panics when it
  finds the columns, and the check catches the panic as it catches every other.
  #example("builtins/blocks/joins.rs", "a_tolerance_of_time_for_a_key_of_numbers_is_a_panic_of_polars_caught_at_the_check")
- *`concat` stacks the rows of `bottom` under those of `top`, as Polars' `UnionArgs` say.*
  `diagonal` matches the columns by name, with nulls where a frame lacks one, and
  `to_supertypes` casts a column of two types to a type of both. Python's four names of `how` are
  these two flags: `vertical` is neither, `diagonal` and `vertical_relaxed` (`to_supertypes`) one
  each, and `diagonal_relaxed` both. A diagonal concat is written `{"options": {"diagonal": true}}`.
  #example("builtins/blocks/stacks.rs", "concat_matches_the_columns_by_name_when_diagonal_and_casts_them_when_to_supertypes")
- *`concat_horizontal` puts the columns of `right` beside those of `left`,* and fills the shorter
  frame with nulls unless `strict` is on; two columns of one name are refused by Polars.
  #example("builtins/blocks/stacks.rs", "concat_horizontal_puts_the_columns_side_by_side_and_fills_the_shorter_frame")

== Polars' options, filled from Polars' defaults

Polars' options types have no defaults of their own in their JSON: read plainly, a file would
have to write the five fields of `JoinArgs` that are not optional to say that a join is a left
join. So a
built-in block puts `Filled<T>` in its args where Polars' options type `T` stands. *`Filled` lays
the fields the file gives over `T::default()` written as JSON, and reads `T` from that,* so
every field left out is Polars' own default. It only reads: the core keeps a node's args as the
file wrote them, so a document saved again still leaves the same fields out.

#snip("../polaroid_builtins/src/filled.rs", item("Filled"), item("lay"))

- *Nothing given is Polars' own default, for every options type the built-ins use.*
  #example("builtins/filled.rs", "nothing_given_is_polars_own_default_for_every_options_type_used")
- *A node may leave out the whole options:* `Filled` has a `Default`, and every built-in block
  marks its options `#[serde(default)]`.
  #example("builtins/filled.rs", "a_node_may_leave_out_the_whole_options")
- *A field the file leaves out is Polars' own default, and a field it gives reaches the value.*
  `{"how": "Left"}` is `JoinArgs::new(JoinType::Left)`.
  #example("builtins/filled.rs", "a_field_the_file_leaves_out_is_polars_own_default", "a_field_the_file_gives_reaches_the_value")
- *An object given in part is filled at its own depth,* as the statistics of Parquet's options
  are. *A list given replaces the default list whole,* and *`null` is a value:* it replaces the
  default, and is refused where the field cannot be null. So *a part that is `null` by default is
  given whole,* with all its fields.
  #example("builtins/filled.rs", "an_object_given_in_part_is_filled_at_its_own_depth", "a_list_given_replaces_the_default_list_whole")
  #example("builtins/filled.rs", "null_is_a_value_that_replaces_the_default_and_not_a_way_to_ask_for_it", "a_part_that_is_null_by_default_is_given_whole")
- *An object is laid key by key only where the default has every key it gives,* and anything
  else replaces the default whole. So *a variant of an enum given in place of another replaces
  it,* and *a variant the default is not is given whole, with all its fields:* the default join
  is `Inner`, so an as-of join writes every field of Polars' `AsOfOptions`. An empty object over a
  default variant with fields lays no key and keeps it: `{"compression": {}}` is Parquet's default
  `Zstd`, not a choice of none.
  #example("builtins/filled.rs", "a_variant_given_in_place_of_another_replaces_it_whole", "a_variant_the_default_is_not_is_given_whole_with_all_its_fields")
- *A key the options do not list is refused at its place, at any depth,* as the core refuses
  every key that the schema of a block's args does not list.
  #example("builtins/filled.rs", "a_key_the_options_do_not_list_is_refused_at_its_place_at_any_depth")
- *A value of the wrong kind is refused with serde's reason, at the field of the options.* The
  options are read from JSON in one piece, so the pointer goes no deeper than that field, and
  the text names the place inside as the core writes a place: "`/nulls_equal`: invalid type:
  string \"yes\", expected a boolean". Options of the wrong kind as a whole have no place inside,
  and the text is serde's reason alone.
  #example("builtins/filled.rs", "a_value_of_the_wrong_kind_is_refused_at_the_options_with_serdes_reason")
- *The schema is Polars' own with no field required.* An object inside it keeps its `required`,
  since its schema is one of the shared `$defs`, such as `StatisticsOptions` or `AsOfOptions`,
  though a file may give it in part too. The core never reads `required`, only the keys a schema
  lists, so only a reader outside the core, such as an editor, could be misled by it.
  #example("builtins/filled.rs", "the_schema_is_polars_own_with_no_field_required")

*A Polars type with no `Default` cannot be `Filled`:* `UnpivotArgsDSL`, `RowIndex` and
`ExplodeOptions` have none, so a block that takes one of them must write its own defaults or ask
for every field. A default with a float that is not a number, or is infinite, would be
written as JSON `null` and refuse every read; none of the types used has one, and the test of
`{}` above would find it.

#note(kind: "Polars 0.55.2")[
  The defaults are Polars' Rust defaults, and a few are not Python's. polaroid takes them as they
  are and does not override them. `AsOfOptions` has `allow_eq` and `check_sortedness` off, where
  Python has both on. `ScanArgsParquet` and `UnifiedScanArgs` always read hive directories, where
  Python's default, `None`, leaves it to the paths given. `CsvWriterOptions::default()` has
  `check_extension` on, where Polars' own JSON takes it as off when it is left out: `Filled` takes
  the first. The defaults of `JoinArgs`, `UnionArgs`, `HConcatOptions`, `SortMultipleOptions` and
  `ParquetWriteOptions` are Python's.
  #example("builtins/filled.rs", "check_extension_of_csv_is_on_as_polars_default_says")
]
