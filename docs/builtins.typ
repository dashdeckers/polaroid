// The chapter of the built-ins: the blocks polaroid ships with, and Polars' options filled as Python's.
#import "figures.typ": *

= Built-ins <builtins>

The crate `polaroid_builtins` is what polaroid ships with. Today it has blocks; later it will
also have the built-in methods of an expression. It uses only the core's public surface, as any
other library of blocks does, and it holds the built-in blocks to four rules.

- *A built-in block's args are Polars' own types, taken whole wherever Polars has one:* an
  expression is Polars' `Expr`, and options are Polars' own options type.
- *A built-in block is one call to Polars,* and refuses only what Polars cannot be asked.
- *A check reads no rows,* as for every block: the columns come from Polars' plan alone.
- *A built-in block follows Python's Polars where it can:* an option a node leaves out gets the
  default of Python's Polars on the same engine (py-polars 1.43 and 1.44 for Polars 0.55.2), so
  that a person who knows Python's Polars meets no surprise. Names and spellings inside Polars'
  types stay Polars' own; the last part of this chapter lists where a block differs, and why.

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
    [`sort`], [`frame`], [`frame`], [`by`: expressions; `options`: Polars' `SortMultipleOptions`],
    [`top_k`, `bottom_k`], [`frame`], [`frame`], [`k`: a count; `by`: expressions; `options`:
      Polars' `SortMultipleOptions`],
    [`unique`], [`frame`], [`frame`], [`options`: Polars' `DistinctOptionsDSL`],
    [`limit`, `tail`], [`frame`], [`frame`], [`n`: a count, 5 if left out],
    [`slice`], [`frame`], [`frame`], [`offset`: a whole number; `length`: a count, every row left
      if left out],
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
  `maintain_order` and `build_side`. *With no `how`, a join is inner,* as in Python.
  #example("builtins/blocks/joins.rs", "join_matches_the_rows_whose_keys_are_equal_and_is_inner_when_how_is_left_out")
- *`build_side` reaches the plan.* It names the frame Polars builds the join's table from, which
  only the streaming engine respects; a left join with it is written
  `{"how": "Left", "build_side": "ForceRight"}`.
  #example("builtins/blocks/joins.rs", "build_side_of_a_join_reaches_the_plan")
- *A join refuses `slice`:* Polars sets it itself and stops on one given.
  #example("builtins/blocks/joins.rs", "a_join_refuses_a_slice_since_polars_sets_it_itself")
- *An as-of join is a `join` whose `how` is Polars' own `AsOf`,* so one block makes every join,
  and *a file writes only the fields of `AsOf` it changes:* `{"how": {"AsOf": {}}}` is Python's
  `join_asof` with its defaults. A tolerance is Polars' scalar, such as `{"Float64": 1.0}`, or a
  length of time as text in `tolerance_str`.
  #example("builtins/blocks/joins.rs", "an_asof_join_is_a_join_whose_how_is_asof_and_needs_only_the_fields_it_changes")
  #example("builtins/blocks/joins.rs", "an_asof_join_matches_each_row_to_the_one_before_it_within_a_tolerance", "an_asof_join_matches_within_the_groups_of_left_by_and_right_by")
  #example("builtins/blocks/joins.rs", "a_tolerance_of_an_asof_join_is_a_length_of_time_for_a_key_of_times")
- *An as-of join matches equal keys and checks that the keys are sorted, unless the file says
  otherwise,* as Python's does; Polars' Rust default has both off. Without the check, keys that
  are not sorted give wrong rows without a word.
  #example("builtins/blocks/joins.rs", "an_asof_join_refuses_keys_that_are_not_sorted_unless_check_sortedness_is_off")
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

Python's `join` and `join_asof` are both a `join` node. Its args are Polars' names, and the
table gives Python's name for each.

#{
  set par(justify: false)
  set text(size: 9pt)
  table(
    columns: (auto, 1fr),
    stroke: (x, y) => if y == 0 { (bottom: 0.6pt + faint) } else { (bottom: 0.3pt + faint.lighten(60%)) },
    inset: (x: 5pt, y: 4pt),
    table.header([*Python*], [*a `join` node*]),
    [`on="a"`], [`left_on` and `right_on`, each `[{"Column": "a"}]`],
    [`how="left"`], [`"how": "Left"`; `"Inner"`, `"Right"`, `"Full"`, `"Semi"`, `"Anti"`, `"Cross"`],
    [`validate="m:1"`], [`"validation": "ManyToOne"`; `"ManyToMany"`, `"OneToMany"`, `"OneToOne"`],
    [`coalesce=None`, `True`, `False`], [`"coalesce": "JoinSpecific"`, `"CoalesceColumns"`, `"KeepColumns"`],
    [`maintain_order="left_right"`], [`"maintain_order": "LeftRight"`; `"None"`, `"Left"`, `"Right"`, `"RightLeft"`],
    [`build_side="auto"`], [`"build_side": null`; `"PreferLeft"`, `"ForceLeft"`, `"PreferRight"`, `"ForceRight"`],
    [`suffix`, `nulls_equal`], [the same names],
    [`lf.join_asof(other, ..)`], [`"how": {"AsOf": {..}}`, with the fields below inside],
    [`strategy="forward"`], [`"strategy": "Forward"`; `"Backward"`, `"Nearest"`],
    [`by_left`, `by_right`; `by`], [`left_by`, `right_by`; both, for `by`],
    [`allow_exact_matches`], [`allow_eq`],
    [`check_sortedness`], [the same name],
    [`tolerance=1.0`; `tolerance="5m"`], [`"tolerance": {"Float64": 1.0}`; `"tolerance_str": "5m"`],
    [`coalesce=True` of `join_asof`], [`"coalesce": "JoinSpecific"`, which coalesces an as-of join],
    [`allow_parallel`, `force_parallel`], [not offered; Polars' defaults are Python's],
  )
}

== Blocks of order and rows

`sort`, `top_k`, `bottom_k` and `unique` take Polars' own options type whole, in `Filled`, as the
blocks of two frames do; `limit`, `tail` and `slice` take a count and an offset of their own.
Each is one call to Polars.

- *`sort` orders the rows by the first key of `by`, then by the next among rows equal in it.*
  With Python's defaults, every key goes up and *nulls come first, whichever way a key goes.*
  `{"by": [{"Column": "t"}]}` is a whole sort.
  #example("builtins/blocks/order.rs", "sort_orders_by_the_first_key_then_the_next_and_puts_nulls_first_either_way")
- *`descending` and `nulls_last` are lists: one entry for each key, or one for all.* Python
  takes a single flag too; here it is always a list, `{"descending": [true]}`, since Polars' JSON
  has a list. A list of another length than `by` is a fault of Polars at stage `Columns`.
  #example("builtins/blocks/order.rs", "sort_takes_an_order_and_a_place_for_nulls_for_each_key", "an_order_of_another_length_than_by_is_a_fault_at_stage_columns")
- *`maintain_order` keeps rows that are equal in every key in the order they came,* which is
  slower; a test of it reads the plan, since a stable order can also come by chance.
  #example("builtins/blocks/order.rs", "maintain_order_of_a_sort_reaches_the_plan")
- *A sort with no keys hands the frame on unchanged,* as Polars and Python do.
  #example("builtins/blocks/order.rs", "a_sort_with_no_keys_hands_the_frame_on_unchanged")
- *`sort`, `top_k` and `bottom_k` refuse two things that Polars would get wrong without a word.*
  Polars' `limit` is a hint that it "might ignore": the rows a node gives would depend on the
  engine. And one selector in `by`, such as `{"Selector": {"ByName": ..}}`, takes one order for
  all its columns: Polars checks a list of orders against the columns the selector finds, and
  then uses only its first entry. A key written one by one takes an order each.
  #snip("../polaroid_builtins/src/blocks/order.rs", item("sortable"))
  #example("builtins/blocks/order.rs", "sort_top_k_and_bottom_k_refuse_a_limit", "one_selector_in_by_refuses_an_order_for_each_of_its_columns")
- *`top_k` keeps the `k` rows that are largest by `by`, largest first, and `bottom_k` the
  smallest, smallest first.* A frame of fewer rows is kept whole, sorted.
  #example("builtins/blocks/order.rs", "top_k_and_bottom_k_keep_the_rows_at_either_end_in_order")
- *`top_k` and `bottom_k` put nulls last, whatever `nulls_last` says:* Polars sets it itself.
  The options are still Polars' sort options whole, for `descending` and `maintain_order`.
  #example("builtins/blocks/order.rs", "top_k_and_bottom_k_put_nulls_last_whatever_nulls_last_says")
- *`descending` turns a key of `top_k` around, so that its smallest come first;* it is Python's
  `reverse`. The ten largest cars, the earliest `t` first among equal cars, are
  `{"k": 10, "by": [{"Column": "car"}, {"Column": "t"}], "options": {"descending": [false, true]}}`.
  #example("builtins/blocks/order.rs", "descending_turns_a_key_of_top_k_around_so_that_its_smallest_come_first")
- *`top_k` and `bottom_k` refuse a `by` with no key,* with which Polars would keep the first `k`
  rows unsorted, as `limit` does.
  #example("builtins/blocks/order.rs", "top_k_and_bottom_k_refuse_no_keys")
- *`unique` drops duplicate rows: of the rows equal in `subset`, it keeps one, as
  `keep_strategy` says.* With no subset every column is compared, and *an empty subset is
  refused:* Polars stops on it, with an error in memory and, as its source reads, with a panic in
  the streaming engine.
  #example("builtins/blocks/unique.rs", "unique_with_no_subset_compares_every_column_and_refuses_an_empty_one")
- *`keep_strategy` keeps the first, the last, or none of each set of duplicates, and `Any` when
  left out,* any row of each, as Python's `keep="any"`. The rows kept come in their order only
  when `maintain_order` is on.
  #example("builtins/blocks/unique.rs", "unique_keeps_the_first_or_the_last_of_each_duplicate_in_their_order_when_asked")
- *A subset may be an expression,* which Polars adds as a column for the comparison and drops
  after it.
  #example("builtins/blocks/unique.rs", "a_subset_of_unique_may_be_an_expression")
- *A subset of selectors that find no column is not refused,* since `valid` sees no columns:
  reading Polars, the streaming engine panics on it at the run.
- *`limit` keeps the first `n` rows and `tail` the last, and both keep five when `n` is left
  out,* as Python's `head` and `tail` do; Polars' Rust has no default.
  #example("builtins/blocks/slices.rs", "limit_and_tail_keep_the_first_and_the_last_rows_and_five_when_n_is_left_out")
- *`slice` keeps `length` rows from the row at `offset` on, and a negative offset counts from
  the end:* -1 is the last row. *With no `length` it keeps every row from there,* as Python's
  `length=None`.
  #example("builtins/blocks/slices.rs", "slice_keeps_rows_from_an_offset_and_a_negative_offset_counts_from_the_end", "slice_with_no_length_keeps_every_row_from_the_offset_on")

The old blocks wrote these args otherwise: `sort`'s `descending` was one flag beside `by`, and
`unique`'s `subset` a list of names of its own. Both are now inside `options`, and an old
file is refused at the field that moved.

#{
  set par(justify: false)
  set text(size: 9pt)
  table(
    columns: (auto, 1fr),
    stroke: (x, y) => if y == 0 { (bottom: 0.6pt + faint) } else { (bottom: 0.3pt + faint.lighten(60%)) },
    inset: (x: 5pt, y: 4pt),
    table.header([*Python*], [*polaroid*]),
    [`sort("a", "b")`], [`"by": [{"Column": "a"}, {"Column": "b"}]`],
    [`descending=True`, `nulls_last=True`], [`"options": {"descending": [true], "nulls_last": [true]}`],
    [`maintain_order`, `multithreaded` of `sort`], [the same names, inside `options`],
    [`top_k(k, by=.., reverse=True)`], [`"k"`, `"by"`, `"options": {"descending": [true]}`],
    [`unique(subset=.., keep="first")`], [`"options": {"subset": [..], "keep_strategy": "First"}`;
      `"Any"`, `"Last"`, `"None"`],
    [`maintain_order` of `unique`], [the same name, inside `options`],
    [`head(n)`, `limit(n)`], [`limit` with `"n"`],
  )
}

== Polars' options, filled from Python's defaults

Polars' options types have no defaults of their own in their JSON: read plainly, a file would
have to write the five fields of `JoinArgs` that are not optional to say that a join is a left
join. So a built-in block puts `Filled<T>` in its args where Polars' options type `T` stands.
*`Filled` lays the fields the file gives over Python's defaults of `T` written as JSON, and
reads `T` from that,* so every field left out is what Python's Polars gives it. It only reads:
the core keeps a node's args as the file wrote them, so a document saved again still leaves the
same fields out.

*Python's defaults are a trait on Polars' own types.* `python()` returns the options Python's
Polars uses when a call leaves them out: Rust's `Default`, unless the impl says otherwise, as
the one of `AsOfOptions` does. `variants()` returns the options once for each enum variant inside
them that has defaults of its own: for `JoinArgs`, an as-of join with Python's as-of defaults.
The compiler checks every field an impl names, so a field that Polars renames fails the build.

#snip("../polaroid_builtins/src/python.rs", item("Python"), part("impl Python for AsOfOptions"))
#snip("../polaroid_builtins/src/filled.rs", item("Filled"), item("lay"))

- *Nothing given is Python's default, for every options type the built-ins use.*
  #example("builtins/python.rs", "nothing_given_is_pythons_default_for_every_options_type_used")
- *A node may leave out the whole options, and gets Python's defaults:* `Filled`'s `Default` is
  `T::python()`, and every built-in block marks its options `#[serde(default)]`.
  #example("builtins/filled.rs", "a_node_may_leave_out_the_whole_options_and_gets_pythons_defaults")
- *A field the file leaves out is Python's default, and a field it gives reaches the value.*
  `{"how": "Left"}` is `JoinArgs::new(JoinType::Left)`.
  #example("builtins/filled.rs", "a_field_the_file_leaves_out_is_pythons_default", "a_field_the_file_gives_reaches_the_value")
- *An object given in part is filled at its own depth,* as the statistics of Parquet's options
  are. *A list given replaces the default list whole,* and *`null` is a value:* it replaces the
  default, and is refused where the field cannot be null. So *a part that is `null` by default is
  given whole,* with all its fields.
  #example("builtins/filled.rs", "an_object_given_in_part_is_filled_at_its_own_depth", "a_list_given_replaces_the_default_list_whole")
  #example("builtins/filled.rs", "null_is_a_value_that_replaces_the_default_and_not_a_way_to_ask_for_it", "a_part_that_is_null_by_default_is_given_whole")
- *An object is laid key by key only where the default has every key it gives,* and anything
  else replaces the default whole. So *a variant of an enum given in place of another replaces
  it,* and *a variant with no default of Python's is given whole, with all its fields.* An empty
  object over a default variant with fields lays no key and keeps it: `{"compression": {}}` is
  Parquet's default `Zstd`, not a choice of none.
  #example("builtins/filled.rs", "a_variant_given_in_place_of_another_replaces_it_whole", "a_variant_with_no_default_of_pythons_is_given_whole_with_all_its_fields")
- *Where the options list Python's default of a variant, a file gives that variant in part:* the
  default join is `Inner`, and `JoinArgs` lists Python's as-of join, so
  `{"how": {"AsOf": {"strategy": "Forward"}}}` has every other field of Python's `join_asof`,
  and *a variant given over its default replaces only the fields it gives.*
  #example("builtins/python.rs", "an_asof_join_given_in_part_is_filled_with_pythons_asof_defaults", "a_variant_given_over_its_default_replaces_only_the_fields_it_gives")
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
  lists, so only a reader outside the core, such as an editor, could be misled by it. The schema
  says nothing of Python's defaults: an editor that shows them takes them from `python()`.
  #example("builtins/filled.rs", "the_schema_is_polars_own_with_no_field_required")
- *`check_extension` of CSV's options is on,* as in Python and in `CsvWriterOptions::default()`,
  where Polars' own JSON takes it as off when it is left out: `Filled` takes the first.
  #example("builtins/python.rs", "check_extension_of_csv_is_on_as_python_says")

*A Polars type with no `Default` cannot be `Filled`:* `UnpivotArgsDSL`, `RowIndex` and
`ExplodeOptions` have none, so a block that takes one of them must write its own defaults or ask
for every field. A default with a float that is not a number, or is infinite, would be
written as JSON `null` and refuse every read; none of the types used has one, and the test of
`{}` above would find it.

== Where a block does not follow Python, and why

*Every default this chapter promises is in one table, beside Rust's own default of that field,*
so a Polars upgrade that moves either one fails the test, and its message says which:
"polaroid's \`/asof/allow_eq\` is no longer Python's true", or "Rust's \`/asof/allow_eq\` is no
longer false: decide it again". The table is also the one place to see where polaroid follows
Python against Rust: there the two values differ.

#snip("builtins/python.rs", part("// each field", end: "});"))

+ *A column is `{"Column": "a"}`, not `"a"`:* an expression is Polars' JSON. Whether a bare
  text where an expression is taken means that column, as in Python, is open.
+ *Polars' options are under `options`, with Polars' field names:* the args are one Polars type
  whole, and the core takes no flattened schema. The tables of `join` and of the blocks of order
  above give Python's names.
+ *The values of a choice are Polars' names:* `"Left"`, `"ManyToOne"` for `"m:1"`,
  `"LeftRight"` for `"left_right"`, `"First"` for `"first"`; `coalesce` is `"JoinSpecific"`, `"CoalesceColumns"` or
  `"KeepColumns"` for `None`, `True` and `False`; `build_side` `"auto"` is `null`.
+ *Python's shortcuts are not taken:* a join's `on`, an as-of join's `by`, one `tolerance` for
  numbers and texts (Polars has `tolerance` and `tolerance_str`), timedeltas, and `concat`'s
  `how`, which is the two flags `diagonal` and `to_supertypes`.
+ *A block has a fixed number of inputs:* three frames are two `concat` nodes.
+ *Not offered:* a join's `allow_parallel` and `force_parallel`; Polars' own (on, off) are
  Python's defaults.
+ *Refusals Python does not have:* a join's `slice`, which Polars sets itself and stops on;
  a sort's `limit`, which Polars may or may not apply; one selector in a sort's `by` with an order
  for each of its columns; `top_k` and `bottom_k` with no key; `unique` with an empty subset.
+ *Lists stay lists:* `descending` and `nulls_last` are lists in Polars' JSON, so a file writes
  `[true]` where Python takes `True`.
+ *Python 2 changed a default that polaroid keeps as Python 1.43 and 1.44 have it,* until Polars
  is upgraded to the engine of Python 2: `concat_horizontal` pads the shorter frame with nulls,
  where Python 2 asks for frames of one height.
