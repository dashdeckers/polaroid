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
  #example("builtins/blocks/expressions.rs", "filter_keeps_the_rows_where_every_predicate_holds")
  #example("builtins/blocks/expressions.rs", "every_predicate_of_filter_sees_the_whole_frame_and_none_keeps_every_row")
- *`group_by` makes one row per group,* with the keys first and a column for each aggregation.
  The groups come in the order they first appear only when `maintain_order` is on, which is
  slower; a file may leave it out, and it is then off. *With no keys, all rows are one group.*
  #example("builtins/blocks/expressions.rs", "group_by_makes_one_row_per_group_in_the_order_they_first_appear_when_asked")
  #example("builtins/blocks/expressions.rs", "group_by_with_no_keys_makes_all_rows_one_group")
- *A file of these blocks checks, with the columns of every frame, and plans.* An expression in
  a file is Polars' own JSON: the literal 2 is `{"Literal": {"Dyn": {"Int": 2}}}`.
  #example("builtins/blocks.rs", "a_file_of_the_four_expression_blocks_checks_and_plans")
- *A column that is not there is a fault of the node at stage `Columns`,* found without a row.
  #example("builtins/blocks.rs", "a_column_that_is_not_there_is_a_fault_of_the_node_at_stage_columns")

== Polars' options, filled from Polars' defaults

Polars' options types have no defaults of their own in their JSON: read plainly, a file would
have to write the six fields of `JoinArgs` that are not optional to say that a join is a left join. So a
built-in block puts `Filled<T>` in its args where Polars' options type `T` stands. *`Filled` lays
the fields the file gives over `T::default()` written as JSON, and reads `T` from that,* so
every field left out is Polars' own default. It only reads: the core keeps a node's args as the
file wrote them, so a document saved again still leaves the same fields out.

#snip("../polaroid_builtins/src/filled.rs", item("Filled"), item("lay"))

- *A field the file leaves out is Polars' own default, and a field it gives reaches the value.*
  `{"how": "Left"}` is `JoinArgs::new(JoinType::Left)`, and `{}` is the default sort.
  #example("builtins/filled.rs", "a_field_the_file_leaves_out_is_polars_own_default", "a_field_the_file_gives_reaches_the_value")
- *An object given in part is filled at its own depth,* as the statistics of Parquet's options
  are.
  #example("builtins/filled.rs", "an_object_given_in_part_is_filled_at_its_own_depth")
- *An object is laid key by key only where the default has every key it gives,* and anything
  else replaces the default whole. So *a variant of an enum given in place of another replaces
  it,* and *a variant the default is not is given whole, with all its fields:* the default join
  is `Inner`, so an as-of join writes every field of Polars' `AsOfOptions`.
  #example("builtins/filled.rs", "a_variant_given_in_place_of_another_replaces_it_whole", "a_variant_the_default_is_not_is_given_whole_with_all_its_fields")
- *A key the options do not list is refused at its place, at any depth,* as the core refuses
  every key that the schema of a block's args does not list.
  #example("builtins/filled.rs", "a_key_the_options_do_not_list_is_refused_at_its_place_at_any_depth")
- *A value of the wrong kind is refused with serde's reason, at the field of the options.* The
  options are read from JSON in one piece, so the pointer goes no deeper than that field, and
  the text names the place inside: "`nulls_equal`: invalid type: string \"yes\", expected a
  boolean".
  #example("builtins/filled.rs", "a_value_of_the_wrong_kind_is_refused_at_the_options_with_serdes_reason")
- *The schema is Polars' own with no field required.* An object inside it keeps its `required`,
  since its schema is one of the shared `$defs`, though a file may give it in part too.
  #example("builtins/filled.rs", "the_schema_is_polars_own_with_no_field_required")

#note(kind: "Polars 0.55.2")[
  The defaults are Polars' Rust defaults, and a few are not Python's. polaroid takes them as they
  are and does not override them. `AsOfOptions` has `allow_eq` and `check_sortedness` off, where
  Python has both on. `ScanArgsParquet` and `UnifiedScanArgs` always read hive directories, where
  Python's default, `None`, leaves it to the paths given. `CsvWriterOptions::default()` has
  `check_extension` on, where Polars' own JSON takes it as off when it is left out: `Filled` takes
  the first. The defaults of `JoinArgs`, `SortMultipleOptions` and `ParquetWriteOptions` are
  Python's.
]
