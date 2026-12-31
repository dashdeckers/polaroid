// The chapter of the built-ins: the blocks polaroid ships with, and Python's defaults.
#import "figures.typ": *

= Built-ins <builtins>

The crate `polaroid_builtins` has every block polaroid ships with except `plot`, which the binary
registers beside them from `polaroid_plot` (@plot), and it has the methods of an expression
(@builtins-methods). It uses only the core's public surface, as any
other library of blocks does, and it holds the built-in blocks to four rules.

- *A built-in block's args are Polars' own types, taken whole wherever Polars has one:* an
  expression is Polars' `Expr`, and options are Polars' own options type.
- *A built-in block is one call to Polars where Polars has the operation,* and refuses only what
  Polars cannot be asked. `table`, `read_excel`, `scan_parquet` under `each_file`, `note` and
  `write_files` are polaroid's own code around Polars.
- *A check reads no rows,* as for every block: the columns come from Polars' plan alone.
- *A built-in block follows Python's Polars where it can:* an option a node leaves out gets the
  default of Python's Polars on the same engine (py-polars 1.43 and 1.44 for Polars 0.55.2), so
  that a person who knows Python's Polars meets no surprise. A block's own fields and the
  characters of CSV are written as in Python. The names and the values inside Polars' types stay
  Polars' own, and each block's table gives Python's names beside them. The last part of this
  chapter lists where a block differs from Python, and why.

Each rule below is pinned by a test in `docs_polaroid/builtins`, named after the rule, but those said to be
measured once or read in Polars' source code. The tests that go through `check` use the core's test
blocks `rows`, a block of literal columns, and `scan`, which scans a CSV file and tells Polars its
columns. *The tests collect their rows with the streaming engine, as a run does* (@run), and a test
whose rows come in no promised order sorts them before it compares.

== The list of blocks

`blocks` returns the entry of every built-in block. *A program makes its registry of the
built-ins and its own blocks,* in one call of `Registry::new`, and a file names each block by
the name it is registered under.

#snip("../polaroid_builtins/src/blocks.rs", item("blocks"))
#example("builtins/blocks.rs", "blocks_returns_every_built_in_block_for_a_registry_beside_a_programs_own")

*Every built-in block that makes a frame keeps two promises, and one test checks each for all
of them at once.*

- *The columns a check finds for a block's frame are those Polars' plan tells,* and they are the
  names and types of the rows a run streams wherever Polars' own rules of types agree with what it
  computes. The test reads a `table` of whole numbers, texts and flags with nulls, and two cases
  where Polars disagrees with itself, both of list columns, are not in it.
- *A check reads no rows, so every block checks over a file whose rows cannot be read.* A block
  that reads a frame reads it from a CSV file that is not there. Each block that reads a file gets
  one whose rows cannot be read. For `scan_parquet` it is a Parquet file with a sound footer,
  since a check of a Parquet scan reads the footer, and rows of bytes of 255, alone and as two
  such files of other columns under `each_file`. For `scan_csv` it is a CSV file with a sound header and a typed
  value that does not fit its type; the check must also find its untyped column as text, though
  its one value is a number. For `read_excel` it is a workbook with a text in a column typed as
  whole numbers. The test then streams each of them to see it fail. So *a value that fails only on
  the rows passes the check and fails at the run.* A `table` reads no file at all, and checks as
  every other fixture does.

*A block whose lists may all be empty checks before any is filled.* `with_columns`, `select`,
`filter`, `group_by`, `sort`, `rename` and `drop` read a list or a map left out as an empty one, so
a card of one that was just added and wired is sound. An arg with no such meaning, as the `rows` of
a `table`, the `on` of a `pivot` or the keys of a `join`, is a fault until it is given. So are the
`aggs` of `rolling` and `group_by_dynamic`, though they may be empty: both blocks need other args
anyway.
#example("builtins/blocks.rs", "a_block_whose_lists_may_all_be_empty_checks_before_any_is_filled")

*Each block that makes a frame comes with a fixture,* a small pipeline in which it works, and a
block added without one fails a test that names it. A fixture's block is that of its last node.
A `note` makes no frame, so it has none.

#example("builtins/promises.rs", "the_columns_of_a_check_are_the_columns_of_a_run")

#{
  set par(justify: false)
  set text(size: 9pt)
  table(
    columns: (auto, auto, auto, 1fr),
    stroke: (x, y) => if y == 0 { (bottom: 0.6pt + faint) } else { (bottom: 0.3pt + faint.lighten(60%)) },
    inset: (x: 5pt, y: 4pt),
    table.header([*block*], [*inputs*], [*outputs*], [*args*]),
    [`scan_parquet`], [none], [`frame`], [`path`: a file, a directory or a glob; `glob`: a flag,
      on if left out; `options`: Polars' `ParquetOptions`; `hive`: Polars' `HiveOptions`;
      `each_file`: a flag, off if left out],
    [`scan_csv`], [none], [`frame`], [`path`: a file, a directory or a glob; `glob`: a flag, on if
      left out; `options`: Polars' `CsvParseOptions`; `has_header`: a flag, on if left out;
      `schema_overrides`: a type for each column named; `skip_rows`, `skip_lines`,
      `skip_rows_after_header`: counts, 0 if left out; `ignore_errors`: a flag, off if left out;
      `raise_if_empty`: a flag, on if left out],
    [`read_excel`], [none], [`frame`], [`path`: an `.xlsx`, `.xlsm` or `.xlsb` file;
      `sheet_name`: the first sheet if left out; `header_row`: counted from 0, the first row with
      a value if left out; `schema_overrides`: a type for each column named],
    [`table`], [none], [`frame`], [`rows`: a list of rows, or an object of columns],
    [`with_columns`], [`frame`], [`frame`], [`exprs`: expressions, none if left out],
    [`select`], [`frame`], [`frame`], [`exprs`: expressions, none if left out],
    [`filter`], [`frame`], [`frame`], [`predicates`: expressions, none if left out],
    [`group_by`], [`frame`], [`frame`], [`by`, `aggs`: expressions, none if left out;
      `maintain_order`: a flag, off if left out],
    [`join`], [`left`, `right`], [`frame`], [`left_on`, `right_on`: expressions; `options`: Polars'
      `JoinArgs`],
    [`concat`], [`top`, `bottom`], [`frame`], [`options`: Polars' `UnionArgs`],
    [`concat_horizontal`], [`left`, `right`], [`frame`], [`options`: Polars' `HConcatOptions`],
    [`sort`], [`frame`], [`frame`], [`by`: expressions, none if left out; `options`: Polars'
      `SortMultipleOptions`],
    [`top_k`, `bottom_k`], [`frame`], [`frame`], [`k`: a count; `by`: expressions; `options`:
      Polars' `SortMultipleOptions`],
    [`unique`], [`frame`], [`frame`], [`options`: Polars' `DistinctOptionsDSL`],
    [`limit`, `tail`], [`frame`], [`frame`], [`n`: a count, 5 if left out],
    [`slice`], [`frame`], [`frame`], [`offset`: a whole number; `length`: a count, every row left
      if left out],
    [`rename`], [`frame`], [`frame`], [`mapping`: a new name by each old one, none if left out;
      `strict`: a flag, on if left out],
    [`drop`], [`frame`], [`frame`], [`columns`: columns and selectors, none if left out;
      `strict`: a flag, on if left out],
    [`drop_nulls`], [`frame`], [`frame`], [`subset`: columns and selectors, every column if left
      out],
    [`with_row_index`], [`frame`], [`frame`], [`name`: `index` if left out; `offset`: a count, 0
      if left out],
    [`unnest`], [`frame`], [`frame`], [`columns`: columns and selectors, every struct if left out;
      `separator`: a text, none if left out],
    [`explode`], [`frame`], [`frame`], [`columns`: columns and selectors; `options`: Polars'
      `ExplodeOptions`, each flag on if left out],
    [`unpivot`], [`frame`], [`frame`], [`on`: columns and selectors, every other column if left
      out; `index`: columns and selectors, none if left out; `variable_name`, `value_name`: texts],
    [`rolling`], [`frame`], [`frame`], [`index_column`: an expression; `period`, `offset`:
      lengths; `group_by`, `aggs`: expressions; `closed`: the ends, `Right` if left out],
    [`group_by_dynamic`], [`frame`], [`frame`], [`index_column`: an expression; `every`,
      `period`, `offset`: lengths; `group_by`, `aggs`: expressions; `closed`, `label`,
      `start_by`: Polars' own, `Left`, `Left`, `WindowBound` if left out; `include_boundaries`],
    [`pivot`], [`frame`], [`frame`], [`on`: a column; `on_columns`: plain values; `index`,
      `values`: columns and selectors, every other column if one is left out;
      `aggregate_function`: an expression over `element()`; `maintain_order`, `separator`,
      `column_naming`],
    [`note`], [none], [none], [`typst`: a text in Typst, empty if left out; `width`: the width of
      the note in points, from 160 to 960, 400 if left out],
    [`write_csv`], [`frame`], [`frame`], [`path`: the file it writes; `options`: Polars'
      `CsvWriterOptions`],
    [`write_parquet`], [`frame`], [`frame`], [`path`: the file it writes; `options`: Polars'
      `ParquetWriteOptions`],
    [`write_files`], [`frame`], [`frame`], [`directory`: the directory it writes; `name`,
      `content`: expressions; `extension`: an expression, told by the bytes if left out],
  )
}

These are not every block a pipeline file can name: the core adds `input` and `output` to every
registry (@core), the binary adds `plot` (@plot), and a plugin adds its groups, such as
`utils.sample` (@utils, "Groups: five steps written with the built-ins").

== Blocks with no input <builtins-sources>

A block with no input makes a frame: `scan_parquet` and `scan_csv` read files on this machine,
and `table` is written in the pipeline file.
*A block names the files it reads in `reads`, its sources: the path as written, a glob
included, and whether Polars reads it as a glob,* and the core compares it with every target of the pipeline (@core,
"Files written and read"), as the runner does with every target of a run (@run).

#snip("../polaroid_builtins/src/blocks/sources/parquet.rs", item("ScanParquet"))

- *`scan_parquet` reads Parquet files with their columns and rows,* as Python's `scan_parquet`
  does: `{"path": "trips/*.parquet"}` is a whole node. `path` is a file, a directory whose files
  are read at any depth below it, or a glob with `*`, `?`, `[..]` and `**`.
  #example("builtins/blocks/sources/parquet.rs", "scan_parquet_reads_a_file_with_its_columns_and_rows", "reads_names_the_path_as_written_a_glob_included_and_whether_polars_reads_it_as_a_glob")
- *A relative path starts at the pipeline's directory,* of `scan_parquet` and of `scan_csv`
  alike: the core joins it in `path` before the block plans (@core).
  #example("builtins/blocks/sources.rs", "a_relative_path_starts_at_the_pipelines_directory")
- *A `[`, `*` or `?` in the name of the pipeline's directory does not change which files a scan
  finds,* for a file, a directory, a glob, `each_file`, a CSV glob or a link. The one exception is
  a directory whose own name has such a character, read with `glob` on: Polars reads it literally
  where it exists as written, and as a glob in such a pipeline's directory, where it finds
  nothing. Read it with `"glob": false`. `path` is a glob by its own characters alone, which
  `ScanPath` notes when the args are read, since the core's join cannot tell it later. A scan
  turns Polars' glob off for a path without one; for a path with one, the core escapes the
  directory's name. A directory still gives the hive columns of its `key=value` directories, which
  Polars would turn off for a path with such a character in it. A directory whose name is no text is
  a fault for a glob, and never another directory's files.
  #snip("../polaroid_builtins/src/blocks/sources.rs", item("ScanPath"))
  #example("builtins/blocks/sources/directory.rs", "every_kind_of_relative_source_reads_in_a_pipelines_directory_whose_name_has_glob_characters", "hive_columns_below_a_directory_are_found_in_a_pipelines_directory_whose_name_has_glob_characters", "a_glob_in_a_pipelines_directory_whose_name_is_not_text_is_a_fault_and_never_anothers_rows")
- *`"glob": false` reads `path` as plain text,* as Python's `glob=False`, so a name such as
  `exports [old]/trips.parquet` can be read; left out, it is on, and `[old]` is one of `o`, `l`
  and `d`. The block hands the core and Polars the same answer, from one method, `ScanPath::glob`.
  #example("builtins/blocks/sources/directory.rs", "glob_off_reads_a_path_as_plain_text_also_in_a_pipelines_directory_whose_name_has_glob_characters")
- *A path that starts with `~` is read below the pipeline's directory,* as any other name:
  polaroid does not expand it, and Polars' scans do not either. A file that is not there is a
  fault that names the whole path.
  #example("builtins/blocks/sources/directory.rs", "a_path_that_starts_with_a_tilde_is_read_below_the_pipelines_directory")
- *The check reads the footer of the first file, never a row,* and the columns are those it
  names. So *files of other columns pass the check and fail at the run* without `each_file`
  (below), in Polars' words: "extra column in file outside of expected schema: b".
  #example("builtins/blocks/sources/parquet.rs", "files_of_other_columns_pass_the_check_and_fail_at_the_run_without_each_file")
- *An empty directory, or a glob that matches no file, is a fault at stage `Columns`,* in Polars'
  words: "expanded paths were empty".
  #example("builtins/blocks/sources/parquet.rs", "an_empty_directory_or_a_glob_of_no_files_is_a_fault_at_stage_columns")
- *A directory that has files of two extensions is a fault at stage `Columns`,* at stage `Plan`
  under `each_file`, with Polars' advice to name the files by a glob such as
  `trips/**/*.parquet`.
  #example("builtins/blocks/sources/parquet.rs", "a_directory_of_two_extensions_is_a_fault_at_columns_or_at_plan_under_each_file")
- *Polars skips an empty file when it lists a directory,* with `each_file` or without.
  #example("builtins/blocks/sources/parquet.rs", "an_empty_file_is_skipped_when_polars_lists_a_directory")
- *Hive columns come for a single directory alone, as in Python:* each directory named
  `key=value` below it gives a column `key`, and a file or a glob gives the columns of its files
  alone. Polars' Rust default
  reads hive columns for every path; polaroid takes Python's `hive_partitioning=None`, which is
  `"enabled": null`, and the table at the end of this chapter has both. *`"enabled": false` turns
  them off for a directory, and `true` on for a file or a glob.*
  #snip("../polaroid_builtins/src/python.rs", part("impl Python for HiveOptions", end: "HiveOptions::default()"))
  #example("builtins/blocks/sources/hive.rs", "hive_columns_come_for_a_single_directory_alone_as_in_python", "hive_enabled_turns_hive_columns_off_for_a_directory_and_on_for_a_file_or_a_glob")
- *A hive value is a number, a date or a text, as Polars reads it,* a date only while
  `try_parse_dates` is on, as it is if left out; `hive.schema` gives the hive columns their types.
  #example("builtins/blocks/sources/hive.rs", "a_hive_value_is_a_number_a_date_or_a_text_and_hive_schema_types_it")
- *A directory whose files sit at other depths of `key=value` directories is a fault at stage
  `Columns`,* as in Python, in words a person can hardly act on: "height of column 'day' (1) does
  not match DataFrame height (2)". `"enabled": false` reads it, and so does `each_file`.
  #example("builtins/blocks/sources/hive.rs", "files_at_other_depths_of_key_value_directories_are_a_fault_unless_hive_is_off")
- *A hive value replaces a file's own column of the same name,* silently and as in Python: a file
  with `day = 7` inside `day=2` reads as `day = 2`, with `each_file` or without.
  #example("builtins/blocks/sources/hive.rs", "a_hive_value_replaces_a_files_own_column_of_that_name")
- *Hive columns come from the path as the person wrote it and what lies below it, never from the
  pipeline's directory or above it,* as Python reads a relative path, and an absolute path counts
  whole; *the exception is a single file or a glob with hive switched on,* which stays Polars'
  own and reads the whole joined path: `up=9` above the pipeline's directory then reads a file's
  `up = 1` as `9`, replacing the file's own column of that name.
  #example("builtins/blocks/sources/hive.rs", "a_key_value_directory_above_the_pipelines_directory_replaces_a_column_where_the_whole_path_is_read")
- *A schema is Polars' JSON of a `Schema`, and its `metadata` must be written:*
  `{"fields": {"a": "Int64"}, "metadata": null}`. One without it is refused at
  `/options/schema/metadata`, with "\`metadata\` needs a value". The same holds for `hive.schema`,
  refused at `/hive/schema/metadata`. *With a schema in `options` the check reads no file:* the
  columns are the schema's, and a file that does not match it fails at the run, "data type mismatch
  for column a".
  #example("builtins/blocks/sources/parquet.rs", "a_schema_needs_its_metadata_and_then_its_columns_are_the_checks")
- *A schema and a glob that matches no file are an empty frame without a fault,* as in Python, so
  a mistyped path then reads nothing without a word.
  #example("builtins/blocks/sources/parquet.rs", "a_schema_and_a_glob_of_no_file_are_an_empty_frame_without_a_fault_as_in_python")

*`each_file` scans each file on its own and stacks the scans by name,* for files whose columns
differ. The block lists the files of `path` as Polars lists them for a scan, scans each with
`glob` off, so that a listed name is that file whatever its characters, and stacks the scans as a
`concat` with `diagonal` and `to_supertypes` does. The listing runs on Polars' own runtime, from
the crate `polars-async`.

#snip("../polaroid_builtins/src/blocks/sources/parquet.rs", item("stacked"))

- *Files of other columns are stacked by name, with nulls where a file lacks a column, and a
  column of two types is cast to a type of both:* an `Int32` and a `Float64` to `Float64`, a
  number and a text to `String`. *Some casts change what a value means:* a date and a number go
  to the number, the date as its count of days; a flag and a number to the number; a `UInt64`
  and an `Int64` to `Float64`, exact only below $2^53$; a date and a text to the text. Two
  types with none in common, a list and a number, are a fault at stage `Columns`.
  #example("builtins/blocks/sources/each_file.rs", "each_file_stacks_files_by_name_with_nulls_where_a_file_lacks_a_column", "each_file_casts_a_column_of_two_types_to_a_type_of_both_which_may_change_its_meaning")
- *Under `each_file` hive is on, unless the node says `"enabled": false`:*
  every `key=value` directory of a file's path as written gives a column, which is null for a
  file whose path has none, so `year=2024/trips` gives `year` and `day`, and a plain scan of that
  directory `day` alone. Each file is scanned with hive off, and Polars' own hive parser reads
  the part of its path as written, with `hive.schema` and `try_parse_dates`.
  #snip("../polaroid_builtins/src/blocks/sources/parquet.rs", item("hived"))
  #example("builtins/blocks/sources/each_file.rs", "each_file_reads_nested_directories_and_a_column_for_each_key_value_one", "under_each_file_hive_columns_come_from_the_path_as_written_and_below")
- *The hive columns of `each_file` are typed per file, and where the values of one key are of
  different kinds across directories, the stacked column is widened as `concat` widens any two
  columns.* A date beside a number becomes the number; `01` beside `x` becomes the text `1`; and
  Spark's null partition beside numbers becomes text. Values of one kind read as a scan of their
  directory reads them. A person who needs one type gives `hive.schema`: a value that does not fit
  it, `2024-01-01` as an `Int64`, stops the plan with Polars' "invalid primitive value found during
  CSV parsing".
  #example("builtins/blocks/sources/each_file.rs", "under_each_file_hive_values_of_one_kind_read_as_a_scan_of_their_directory_reads_them", "under_each_file_hive_values_of_two_kinds_are_typed_per_file_and_widened_as_concat_widens", "under_each_file_hive_schema_gives_values_of_two_kinds_one_type_or_stops_where_one_does_not_fit")
- *A listing that finds no file is refused at `/path`,* at stage `Plan`: "no file is found at
  \`trips\`". Polars' own text, "empty container given", does not say what is wrong.
  #example("builtins/blocks/sources/each_file.rs", "each_file_over_a_directory_or_a_glob_of_no_files_is_refused_at_path")
- *A `[` in `path` begins a glob, and `[[]` is the `[` itself; in a file that `each_file` lists,
  it is part of the name.*
  #example("builtins/blocks/sources/each_file.rs", "a_bracket_in_a_name_is_a_glob_in_path_but_not_in_a_file_that_each_file_lists")
- *`each_file` costs a listing of the files at every plan,* once at the check, and at a run once
  for each time the run plans the node, which is twice or more with kept frames (@run). A path as
  written with a `key=value` directory adds the footer of each file. *So a footer is read for each
  file at the check, and a scan is made for each file in the plan,* which is what a run feels.
  Measured once in a test build over 500 files of one row in 7 `day=` directories: the check takes
  23 ms with `each_file` and 4 ms without, the plan 1.7 ms and 0.2 ms, and the run 0.95 s and 15 ms.
- *Polars' faults at the run may advise options of Python that a node does not offer:* "pass
  extra_columns='ignore' in scan options" for files of other columns, and "pass
  cast_options=pl.ScanCastOptions(integer_cast='upcast')" for a column of another type. In
  polaroid the way to both is `each_file`.

*A pipeline cannot set the rest of Polars' scan args.* `n_rows` and `row_index_name` are the blocks
`slice` and `with_row_index`; the policies of missing, extra and cast columns are what
`each_file` is for; the cloud options have no use, since a block reads local files only; `cache`,
`rechunk` and the prefix of hidden files keep Polars' defaults. `include_file_paths`, a column of
each row's file, is not offered.

#{
  set par(justify: false)
  set text(size: 9pt)
  table(
    columns: (auto, 1fr),
    stroke: (x, y) => if y == 0 { (bottom: 0.6pt + faint) } else { (bottom: 0.3pt + faint.lighten(60%)) },
    inset: (x: 5pt, y: 4pt),
    table.header([*Python*], [*polaroid*]),
    [`pl.scan_parquet(source, ..)`], [a `scan_parquet` node with `"path"`],
    [`hive_partitioning=None`; `True`, `False`], [`"hive": {"enabled": null}`; `true`, `false`],
    [`hive_schema`, `try_parse_hive_dates`], [`schema` and `try_parse_dates`, inside `hive`],
    [`schema`, `low_memory`, `use_statistics`], [the same names, inside `options`],
    [`parallel="auto"`], [`"parallel": "Auto"`; `"None"`, `"Columns"`, `"RowGroups"`,
      `"Prefiltered"`],
    [`pl.concat([pl.scan_parquet(f, hive_partitioning=True, glob=False) for f in files],
      how="diagonal_relaxed")`, with `files` Polars' listing, sorted by path and relative to the
      pipeline's directory],
      [`"each_file": true`],
    [`glob=True`; `False`], [`"glob": true`; `false`],
    [`n_rows`, `row_index_name`, `include_file_paths`, `missing_columns`,
      `extra_columns`, `cast_options`, `rechunk`, `cache`, `storage_options`], [not offered],
  )
}

*`scan_csv` reads CSV files as one frame, and every column is text unless the node gives its
type.* `{"path": "cases.csv"}` is a whole node. A check reads no rows, so the columns come from the
header alone: polaroid fixes Polars' length of inference at 0, which is Python's
`infer_schema=False`. *This is where polaroid differs from Python, which infers each column's type
from its first 100 rows:* a check would have to read rows, and a type found in 100 rows can still
be wrong in the 101st. `schema_overrides` gives a column its type by name, and the reader parses
the text as that type, as Python's `schema_overrides` does.

#snip("../polaroid_builtins/src/blocks/sources/csv.rs", item("ScanCsv"))

- *Every column is text, from the header alone.* `path` is a file, a directory or a glob; for a
  directory or a glob the check reads the header of every file and asks them to agree, as Python
  1.43 and 1.44 do, where Polars' Rust reads ten. *A file compressed with gzip or zstd is read as
  the plain file,* found by its first bytes, at the check and at the run; the check decompresses
  only the start.
  #example("builtins/blocks/sources/csv.rs", "scan_csv_reads_every_column_as_text_from_the_header_alone")
- *`schema_overrides` reads each column it names as its type.* A type is Polars' JSON of a
  `DataType`: `"Int64"`, `"UInt64"`, `"Float64"`, `"Boolean"`, `"String"`, `"Date"`, `"Time"`,
  `{"Decimal": [10, 2]}` and `{"Datetime": ["Milliseconds", null]}`, whose unit is
  `"Milliseconds"`, `"Microseconds"` or `"Nanoseconds"`. A column is typed in the reader and
  not by a later cast, since Polars casts no text to a flag, and a cast of text to a date is
  deprecated.
  #example("builtins/blocks/sources/csv/types.rs", "schema_overrides_reads_each_column_it_names_as_its_type")
- *A zone is written as an object,* `{"Datetime": ["Microseconds", {"inner": "UTC"}]}`, and text
  without an offset in a zoned column is read as UTC, as in Python. *A zone Polars cannot parse
  is refused at its column:* "Polars knows no time zone \`Mars/Base\`; write one such as \`UTC\`
  or \`Europe/Amsterdam\`"; Polars itself would let it pass the check and panic at the run.
  #example("builtins/blocks/sources/csv/types.rs", "a_zone_is_an_object_and_naive_text_in_a_zoned_column_is_read_as_utc", "a_zone_that_polars_cannot_parse_is_refused_at_its_column")
- *A nested, binary, null or duration type passes the check and fails at the run* once rows
  arrive, as in Python: "unsupported data type when reading CSV".
  #example("builtins/blocks/sources/csv/types.rs", "a_nested_binary_null_or_duration_type_passes_the_check_and_fails_at_the_run_as_in_python")
- *A type for a column the file lacks is refused at its name,* at stage `Plan`: "the file has no
  column \`sped\`". Polars would leave the misspelt column as text without a word. The block
  reads the header a second time to see it, only when the node gives types, and leaves Polars'
  own faults, such as a file that is not there, to stage `Columns`.
  #snip("../polaroid_builtins/src/blocks/sources/csv.rs", item("lacks"))
  #example("builtins/blocks/sources/csv/types.rs", "a_type_for_a_column_the_file_lacks_is_refused_at_its_name")
- *`try_parse_dates` is refused,* since with every column text it finds no date and leaves the
  column text without a word: "give the column the type \`Date\` or \`Datetime\` in
  \`schema_overrides\`".
  #example("builtins/blocks/sources/csv.rs", "try_parse_dates_is_refused_since_every_column_is_text_unless_typed")
- *The separator, the quote, the end of a line and a comment's single character are characters,*
  as for `write_csv` (below): `{"separator": ";", "quote_char": "'", "eol_char": "|"}`. *A quote
  of `null` turns quoting off,* as Python's `quote_char=None`. *A comment prefix is Polars'
  choice of `{"Single": "#"}`, one character, or `{"Multi": "//"}`, a text,* where Python takes
  either as one text.
  #example("builtins/blocks/sources/csv.rs", "the_separator_the_quote_and_the_end_of_a_line_are_characters", "a_quote_of_null_turns_quoting_off")
  #example("builtins/blocks/sources/csv.rs", "a_comment_prefix_is_one_character_in_single_or_a_text_in_multi")
- *A file without a header names its columns `column_1`, `column_2`, …,* when `has_header` is
  false; they are typed by those names.
  #example("builtins/blocks/sources/csv.rs", "a_file_without_a_header_names_its_columns_column_1_column_2")
- *A file that is not there, an empty file, and a glob of files whose headers differ are faults
  at stage `Columns`,* in Polars' words: "No such file or directory", "empty CSV", "schema
  lengths differ" or "schema names differ", also for the twelfth file of a glob.
  #example("builtins/blocks/sources/csv.rs", "a_missing_file_an_empty_file_and_a_glob_of_other_headers_are_faults_at_stage_columns")
  #example("builtins/blocks/sources/csv.rs", "every_header_of_a_glob_is_read_at_the_check_as_in_python")
- *A row with more fields than the header, and a value that does not fit its type, pass the check
  and fail at the run:* "found more fields than defined in 'Schema'", unless
  `truncate_ragged_lines` is on, and "could not parse \`x\` as dtype \`i64\` at column 'a'".
  Polars' advice after each names Python's arguments, and is left out.
  #example("builtins/blocks/sources/csv.rs", "a_ragged_row_or_a_value_that_does_not_fit_its_type_fails_at_the_run_alone")
- *`skip_rows`, `skip_lines` and `skip_rows_after_header` skip rows as Python's do,* each 0 if
  left out: `skip_rows` before the header, counting a quoted line break as part of its row;
  `skip_lines` before the header, counting every line break; `skip_rows_after_header` below it.
  The check reads the header where the skipped rows end.
  #example("builtins/blocks/sources/csv/rows.rs", "skip_rows_keeps_a_quoted_line_break_in_its_row_where_skip_lines_cuts_at_every_one", "skip_rows_after_header_skips_the_rows_below_the_header")
- *`ignore_errors` reads a value that does not parse as its column's type as null,* where it
  would stop the run; off if left out, as in Python. With every column text unless typed, it
  matters only for a column of `schema_overrides`; a ragged row still stops the run.
  #example("builtins/blocks/sources/csv/rows.rs", "ignore_errors_reads_a_value_that_does_not_parse_as_its_type_as_null")
- *`raise_if_empty` off reads an empty file as a frame of no columns,* where on, as it is if left
  out, the file is a fault at stage `Columns`. A column that a later node names is then a fault
  there.
  #example("builtins/blocks/sources/csv/rows.rs", "raise_if_empty_off_reads_an_empty_file_as_a_frame_of_no_columns", "the_fields_of_rows_left_out_read_as_their_defaults_written_out")

*A pipeline cannot set the rest of Polars' CSV args:* `new_columns` and Python's
`with_column_names` (the block `rename`), `n_rows` and the row index with its offset (`slice`,
`with_row_index`), a whole `schema` (`schema_overrides` types by name), the length of inference
(fixed at 0) and the files of inference (fixed at every file), `low_memory`, `rechunk`, `cache`,
`include_file_paths`, `missing_columns`, and the cloud options.

#{
  set par(justify: false)
  set text(size: 9pt)
  table(
    columns: (auto, 1fr),
    stroke: (x, y) => if y == 0 { (bottom: 0.6pt + faint) } else { (bottom: 0.3pt + faint.lighten(60%)) },
    inset: (x: 5pt, y: 4pt),
    table.header([*Python*], [*polaroid*]),
    [`pl.scan_csv(source, ..)`], [a `scan_csv` node with `"path"`],
    [`infer_schema=False`], [what every `scan_csv` does; `infer_schema_length` is not offered],
    [`infer_schema_files`, every file], [what every `scan_csv` does; not offered],
    [`has_header`, `schema_overrides`], [the same names; a type is Polars' JSON, `"Int64"`],
    [`glob=True`; `False`], [`"glob": true`; `false`],
    [`separator=";"`, `quote_char="'"`, `eol_char`], [the same names and characters, inside
      `options`],
    [`quote_char=None`], [`"quote_char": null`],
    [`comment_prefix="#"`; `"//"`], [`"comment_prefix": {"Single": "#"}`; `{"Multi": "//"}`],
    [`null_values="NA"`; `["NA", ""]`; `{"a": "NA"}`], [`"null_values": {"AllColumnsSingle":
      "NA"}`; `{"AllColumns": ["NA", ""]}`; `{"Named": [["a", "NA"]]}`],
    [`empty_string_is_null=True`], [`"missing_is_null": true`],
    [`encoding="utf8-lossy"`], [`"encoding": "LossyUtf8"`; `"Utf8"`],
    [`truncate_ragged_lines`, `decimal_comma`], [the same names, inside `options`],
    [`try_parse_dates=True`], [refused: a type in `schema_overrides`],
    [`skip_rows`, `skip_lines`, `skip_rows_after_header`, `ignore_errors`, `raise_if_empty`],
      [the same names and values],
    [`new_columns`, `with_column_names`, `schema`, `n_rows`, `row_index_name`,
      `row_index_offset`, `include_file_paths`, `missing_columns`, `low_memory`, `cache`,
      `storage_options`], [not offered],
  )
}

*Three of Polars' values are the ones a Python user of `scan_csv` meets first:* `"comment_prefix":
"#"`, `"null_values": "NA"` and `"encoding": "utf8-lossy"` are each refused with Polars' list of
variants, and the table above gives the forms that are read.

*`table` is a frame written in the pipeline file,* as rows or as columns, here the same frame
twice. Data of any size belongs in a file of its own, read by a scan.

```json
{"rows": [{"name": "a", "limit": 3}, {"name": "b", "limit": 4.5}]}
{"rows": {"name": ["a", "b"], "limit": [3, 4.5]}}
```

#snip("../polaroid_builtins/src/blocks/sources/table.rs", item("Table"))

- *A table of rows has a column for each key, in the order the keys first appear from the top,*
  and a row that lacks a key is null there.
  #example("builtins/blocks/sources/table.rs", "a_table_of_rows_has_a_column_per_key_in_the_order_keys_first_appear")
- *A table of columns is the same frame, with its columns in the order written.*
  #example("builtins/blocks/sources/table.rs", "a_table_of_columns_is_the_same_frame_with_its_columns_in_the_order_written")
- *Each column is typed by the core's one rule for a value of the file,* its `series` (@core, "A
  value where an expression is taken"): whole numbers are 64 bits wide, a `UInt64` above the
  largest `Int64`; a column with one float makes every number in it a float; and a date is text
  until a node casts it. A list or an object in a cell is a list or a struct, and a column whose
  values Polars would cast to one type is refused, such as `[1]` beside `[2.5]`.
  #example("builtins/blocks/sources/table.rs", "a_column_with_one_float_makes_every_number_in_it_a_float")
- *A table may be a value of the file,* `{"rows": {"$value": "limits"}}`, which the core resolves
  before the block reads it.
  #example("builtins/blocks/sources/table.rs", "a_table_given_as_a_value_of_the_file_reads_the_named_value")
- *`rows` of neither form are refused at `/rows`,* with an example of each form in the reason.
  #example("builtins/blocks/sources/table.rs", "rows_of_neither_form_are_refused_at_rows_with_both_forms_shown")
- *A column of two types, and columns of other lengths, are faults at `/rows` at stage `Plan`,*
  the first in the core's words after the column's name, "\`limit\`: the values are not of one
  type: \`3\` would be cast to str; …", the second in Polars': "height of column 'limit' (1)
  does not match height of column 'name' (2)".
  #example("builtins/blocks/sources/table.rs", "a_column_of_two_types_or_of_another_length_is_refused_at_rows")
- *An empty table, `[]` or `{}`, is a frame of no columns and no rows,* and what follows treats
  it as Polars treats any such frame: a column it names is a fault at stage `Columns`, and a
  literal that `with_columns` adds makes one row, as in Python. *A frame of no rows that stays
  empty has a column of no values,* `{"a": []}`.
  #example("builtins/blocks/sources/table.rs", "an_empty_table_has_no_rows_and_a_literal_adds_one_unless_it_has_a_column")
- *A table reads no file:* `reads` names nothing, so the core has no path to compare.
  #example("builtins/blocks/sources/table.rs", "a_table_reads_no_file")

*`read_excel` reads one sheet of a workbook as a frame, and every column is text unless the node
gives its type,* as `scan_csv` does. `{"path": "overview.xlsx", "sheet_name": "Messungen"}` is a
whole node. It reads with calamine, the reader under Python's default engine, and Polars itself
reads no workbook. *A check opens the workbook and reads the header row alone,* cell by cell, and
no row below it; but opening an `.xlsx` file loads its list of shared texts, which is the
reader's cost. *The run reads the sheet whole into memory,* since calamine has no reader of a part
of a sheet, and the node is not streamed, though the nodes after it are. A later `select` or
`filter` cannot narrow the read, so a typed column that a later node drops still fails the run.

#example("builtins/blocks/sources/excel.rs", "a_check_reads_the_header_row_alone_so_broken_rows_below_it_fail_only_at_the_run")

#snip("../polaroid_builtins/src/blocks/sources/excel.rs", item("ReadExcel"))

- *The names come from the first row that holds a value,* each cell's text, and every column is
  text. A cell without a name has no column, and a row with no value is a row of nulls.
  #example("builtins/blocks/sources/excel.rs", "a_sheet_is_read_with_its_names_from_the_first_row_that_holds_a_value_every_column_as_text")
- *`header_row` takes the names from another row, counted from 0, as calamine counts and as
  Python's engine does,* while Excel shows rows from 1: the row Excel calls 3 is `"header_row": 2`.
  The rows above it are not read.
  #example("builtins/blocks/sources/excel.rs", "header_row_2_takes_the_names_from_the_third_row_as_rows_count_from_0")
- *No `sheet_name` reads the first sheet,* and a sheet the workbook lacks is refused at
  `/sheet_name`, with the names of those it has; a workbook that cannot be read is refused at
  `/path`, with calamine's reason. A chart sheet, named or first, is refused at `/path` with
  calamine's reason too, and a hidden first sheet is read when no `sheet_name` is given.
  #example("builtins/blocks/sources/excel.rs", "no_sheet_name_reads_the_first_sheet", "a_sheet_the_workbook_lacks_is_refused_at_sheet_name_and_a_missing_file_at_path")
- *Only `.xlsx`, `.xlsm` and `.xlsb` are read, in any case of the extension;* `.xls` and `.ods`
  are refused at `/path`, since calamine reads their header only with every row of the
  sheet. The block opens a workbook as the kind its extension names and never tries each kind,
  so no other file is read whole at the check.
  #example("builtins/blocks/sources/excel.rs", "an_xls_or_an_ods_workbook_is_refused_at_path_whatever_the_case_of_its_extension")
- *A whole number reads `3` wherever it stands, also from a cell that stores it as a float,* so
  an id joins with the same id read from a CSV file; a whole float below $2^63$ is an integer, as
  Python's engine makes a whole float column `Int64`. A fraction reads as Polars writes it, `3.25`.
  #example("builtins/blocks/sources/excel/cells.rs", "a_whole_number_reads_3_wherever_it_stands_and_a_fraction_as_polars_writes_it")
- *Each cell of an untyped column reads as its own text, whatever its neighbours:* a date beside a
  plain number reads `2024-01-15 12:00:00` and the number `45307`, `3` beside `TRUE` reads `3` and
  `true`, and a span of time, a cell shown as `[h]:mm:ss`, reads `1d 12h`. *A typed column whose
  cells are of several kinds is cast from that text,* numbers whole and fractional being one kind,
  so a date column with a plain number in it fails the run with the column's name and the number,
  and no date is turned into a number.
  #example("builtins/blocks/sources/excel/cells.rs", "each_cell_of_an_untyped_column_reads_as_its_own_text_whatever_its_neighbours", "a_typed_column_of_mixed_kinds_is_cast_from_text_and_fails_the_run_naming_it")
- *An error cell reads as its text,* `#DIV/0!`, so a column typed as numbers fails at the run
  with it in Polars' reason, and never turns it into a null without a word.
  #example("builtins/blocks/sources/excel/cells.rs", "an_error_cell_reads_as_its_text")
  #example("builtins/blocks/sources/excel.rs", "an_error_cell_in_a_typed_column_fails_the_run_with_its_text_also_when_a_select_drops_it")
- *`schema_overrides` casts the column it names to its type at the run,* and a date cell given a
  `Datetime` type keeps its time. A zone given in the type reads Excel's wall time as UTC, as
  Python does. A type for a column the header lacks is refused at its name, "the file has no
  column \`nope\`", and a zone Polars cannot parse as for `scan_csv`.
  #example("builtins/blocks/sources/excel/cells.rs", "a_type_given_by_name_casts_the_column_a_date_keeps_its_time_and_a_zone_takes_it_as_utc")
  #example("builtins/blocks/sources/excel.rs", "a_type_for_a_column_the_header_lacks_or_a_zone_polars_cannot_parse_is_refused_at_its_place")
- *A date cell is a date-time, and as text it reads `2024-01-15 00:00:00`.* A time-of-day cell, a
  serial below 1, reads as a date-time on 1899-12-31, the day calamine counts it on (on 1904-01-01
  in a workbook of the 1904 date system), and a `Time` type takes its time of day. The block counts
  the days in a few lines of its own, with no crate of dates, as calamine's `as_datetime` counts
  them, which Python's engine uses, so Excel's 1900-02-29, a day that never was, reads 1900-02-28.
  #example("builtins/blocks/sources/excel/cells.rs", "a_date_and_a_time_of_day_read_as_datetimes_as_text_when_untyped_and_a_time_takes_the_time", "a_1904_workbook_counts_from_1904_and_excels_1900_02_29_reads_1900_02_28")
- *Repeated names are renamed as Polars' CSV reader renames them:* `n`, `n_duplicated_0`,
  `n_duplicated_1`. A name that collides with such a made-up name, as in `n, n, n_duplicated_0`,
  passes the check and fails at the run.
  #example("builtins/blocks/sources/excel.rs", "repeated_names_become_name_and_name_duplicated_0_and_one_that_collides_fails_the_run")
- *An empty sheet is a frame of no columns and no rows.*
  #example("builtins/blocks/sources/excel.rs", "an_empty_sheet_is_a_frame_of_no_columns")
- *Each `read_excel` node opens its workbook itself, even when two nodes read the same sheet in the
  same way.* A node that several nodes read is read once within one collect; a reader below a
  kept frame and one beside it read it in two collects (@run, "Kept frames first"). Polars merges
  two functions of one name over one frame, and a function knows only its name, so each `plan` of
  the block starts from a frame of its own. The tests run two nodes through the runner, with every
  optimization of a run: two sheets, two workbooks, two header rows and two sets of types stay
  apart, and the same sheet read twice has equal rows.
  #example("builtins/blocks/sources/excel/apart.rs", "two_maps_of_one_name_over_one_frame_merge_in_polars", "two_nodes_on_two_sheets_of_one_workbook_keep_their_own_rows_in_one_run", "the_same_sheet_read_twice_has_equal_rows")

#note(kind: "Polars 0.55.2")[
  Polars' Rust has no `read_excel`; the block follows Python's `pl.read_excel` with its default
  engine, calamine, and differs where a check or a pipeline asks it to:
  - no type is found from the rows, since a check reads no rows: Python finds each column's type
    from them, and makes a whole float an integer and a date at midnight a `Date`;
  - one sheet by `sheet_name` alone, no `sheet_id` and no `table_name`, since a position moves
    when a sheet is added and a node has one frame;
  - `header_row` is an arg of its own, where Python passes it to the engine in `read_options`,
    and there is no `has_header`, `engine`, `engine_options` or `read_options`;
  - no `columns`: the block `select` keeps the columns a pipeline needs;
  - one workbook by its path, no list, glob or open file, and no `include_file_paths`, since a
    node reads one file it names;
  - a row with no value stays a row of nulls, where Python's `drop_empty_rows` drops it,
    since the frame shows the sheet as it is;
  - a column without a name is not read, where Python names it `__UNNAMED__` and drops it only
    if it is empty, since a check cannot tell from the header whether it is; and an empty sheet
    is a frame of no columns, where Python's `raise_if_empty` stops with an error.
]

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
  null. *Each predicate sees the whole frame,* not the rows the one before let through, and *no
  predicate keeps every row,* as Python's `filter()` does.
  #example("builtins/blocks/expressions.rs", "filter_keeps_the_rows_where_every_predicate_holds", "filter_drops_a_row_where_a_predicate_is_null")
  #example("builtins/blocks/expressions.rs", "every_predicate_of_filter_sees_the_whole_frame_and_none_keeps_every_row")
- *`group_by` makes one row per group,* with the keys first and a column for each aggregation.
  The groups come in the order they first appear only when `maintain_order` is on, which is
  slower; a pipeline file may leave it out, and it is then off. *With no keys, all rows are one
  group.*
  #example("builtins/blocks/expressions.rs", "group_by_makes_one_row_per_group_in_the_order_they_first_appear_when_asked")
  #example("builtins/blocks/expressions.rs", "group_by_with_no_keys_makes_all_rows_one_group")
- *`group_by` with no aggregations makes the keys alone, and with neither keys nor aggregations
  it makes no columns,* as Python's Polars does for the same call: Polars turns a `group_by`
  without keys into a `select`, and a `select` of nothing keeps the count of rows and no column.
  Neither is refused.
  #example("builtins/blocks/expressions.rs", "group_by_with_no_aggs_makes_the_keys_and_with_neither_no_columns_as_python")
- *A pipeline file of these blocks checks, with the columns of every frame, and plans.* An
  expression in a file is Polars' own JSON: the literal 2 is `{"Literal": {"Dyn": {"Int": 2}}}`.
  #example("builtins/blocks.rs", "a_file_of_the_four_expression_blocks_checks_and_plans")
- *A column that is not there is a fault of the node at stage `Columns`,* found without a row.
  #example("builtins/blocks.rs", "a_column_that_is_not_there_is_a_fault_of_the_node_at_stage_columns")

== Blocks of two frames

`join`, `concat` and `concat_horizontal` read two frames, and each takes Polars' own options
type whole, in `Filled` (below): a node writes only the fields it changes, or no options at all.

*A block has a fixed number of inputs,* so these take exactly two frames.
Python's `concat` takes a list of any length; here three frames are two `concat` nodes, the
second stacking a frame onto the first one's. A node with an input that is not wired is
incomplete, not faulty, as every node is.

- *`join` joins the `left` frame to the `right` frame where the keys match.* `left_on` and
  `right_on` are lists of expressions, matched by place; Python's `on`, for
  the same keys on both sides, is not an arg, so a pipeline file writes the keys on both sides.
  `options` is Polars' `JoinArgs`: `how`, with every join this build of Polars has (`Inner`, `Left`,
  `Right`, `Full`, `Semi`, `Anti`, `Cross`, `AsOf`), `suffix`, `validation`, `coalesce`,
  `nulls_equal`, `maintain_order` and `build_side`. *With no `how`, a join is inner,* as in Python.
  #example("builtins/blocks/joins.rs", "join_matches_the_rows_whose_keys_are_equal_and_is_inner_when_how_is_left_out")
- *A column in both frames gets the suffix `_right`, and an as-of join keeps one key column,* as
  in Python. Polars' JSON writes the suffix as `null` and the as-of `coalesce` as
  `"JoinSpecific"`, where Python sends `"_right"` and `True`, so this test pins what they do.
  #example("builtins/blocks/joins.rs", "a_column_in_both_frames_gets_the_suffix_right_and_an_asof_join_keeps_one_key")
- *`build_side` reaches the plan.* It names the frame Polars builds the join's hash table from, which
  only the streaming engine respects; a left join with it is written
  `{"how": "Left", "build_side": "ForceRight"}`.
  #example("builtins/blocks/joins.rs", "build_side_of_a_join_reaches_the_plan")
- *A key that its side of a join lacks is refused at that key,* with the columns that side has: "the
  left frame has no column \`customer\`: it has \`id\`, \`amount\`".
  #example("builtins/blocks/joins.rs", "a_key_that_its_side_of_a_join_lacks_is_refused_at_that_key")
- *A join refuses `slice`:* Polars sets it itself and stops on one given.
  #example("builtins/blocks/joins.rs", "a_join_refuses_a_slice_since_polars_sets_it_itself")
- *An as-of join is a `join` whose `how` is Polars' own `AsOf`,* so one block makes every join,
  and *a pipeline file writes only the fields of `AsOf` it changes:* `{"how": {"AsOf": {}}}` is
  Python's `join_asof` with its defaults. A tolerance is Polars' scalar, such as `{"Float64": 1.0}`,
  or a length of time as text in `tolerance_str`.
  #example("builtins/blocks/joins.rs", "an_asof_join_is_a_join_whose_how_is_asof_and_needs_only_the_fields_it_changes")
  #example("builtins/blocks/joins.rs", "an_asof_join_matches_each_row_to_the_one_before_it_within_a_tolerance", "an_asof_join_matches_within_the_groups_of_left_by_and_right_by")
  #example("builtins/blocks/joins.rs", "a_tolerance_of_an_asof_join_is_a_length_of_time_for_a_key_of_times")
- *An as-of join matches equal keys and checks that its keys are sorted, unless the pipeline file
  says otherwise,* as Python's does; Polars' Rust default has both off. Without the check, keys that
  are not sorted give wrong rows without a word. *With `left_by` and `right_by` Polars skips its
  check* in both engines (it documents this under `check_sortedness`, and Python warns), *so
  polaroid adds the window blocks' filter to each side, within its groups, and the run stops*
  where a key goes down: "\`t\` of the left frame goes down here: sort the frame by it before
  \`join\`" (@builtins-windows). Groups each sorted but not sorted overall pass unchanged; empty
  lists of groups are no groups, and Polars checks itself that the keys are sorted. A key that is
  not there is refused at that key, as in every join. *Within groups the filter
  costs more:* Polars has no streaming step for it, so each side passes an in-memory step, a
  filter after the join on a left column does not reach the left frame's scan, and the join
  took 47.8 ms where it took 22.6 ms over a million sorted rows. Without the filter each side was
  already whole in memory, in Polars' in-memory join or in the sort that ordered it; this step
  has it once more, so at worst a side is in memory twice (read from the physical plans, not
  measured). `check_sortedness: false` takes the filter out for input known to be sorted, and then nothing is
  checked, as the file says.
  #example("builtins/blocks/joins.rs", "an_asof_join_with_left_by_and_right_by_over_unsorted_keys_stops_unless_check_sortedness_is_off", "an_asof_join_with_groups_sorted_within_each_and_not_overall_passes_unchanged")
  #example("builtins/blocks/joins.rs", "an_asof_join_with_empty_groups_has_no_groups_and_polars_checks_its_keys", "an_asof_join_with_groups_over_a_missing_key_is_refused_at_that_key")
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
  frame with nulls unless `strict` is on, as Python 1.43 and 1.44 do while they warn that this
  padding is deprecated; two columns of one name are refused by Polars.
  #example("builtins/blocks/stacks.rs", "concat_horizontal_puts_the_columns_side_by_side_and_fills_the_shorter_frame")

Python's `join` and `join_asof` are both a `join` node. Its options have Polars' names and
values, and the table gives Python's name for each.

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
    [`coalesce=None`, `True`, `False`], [`"coalesce": "JoinSpecific"`, `"CoalesceColumns"`,
      `"KeepColumns"`],
    [`maintain_order="left_right"`], [`"maintain_order": "LeftRight"`; `"None"`, `"Left"`,
      `"Right"`, `"RightLeft"`],
    [`build_side="auto"`], [`"build_side": null`; `"PreferLeft"`, `"ForceLeft"`,
      `"PreferRight"`, `"ForceRight"`],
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
  Polars' `limit` is a hint that it "might ignore": the rows a node makes would depend on the
  engine. And one selector in `by`, such as `{"Selector": {"ByName": ..}}`, takes one order for
  all its columns: Polars checks a list of orders against the columns the selector finds, and
  then uses only its first entry. The refusal points at the list that is too long; a key written
  one by one takes an order each.
  #snip("../polaroid_builtins/src/blocks/order.rs", item("sortable"))
  #example("builtins/blocks/order.rs", "sort_top_k_and_bottom_k_refuse_a_limit", "one_selector_in_by_refuses_an_order_for_each_of_its_columns_at_the_list_too_long")
- *A sort whose selectors find no column hands the frame on unchanged,* as a sort with no keys
  does: Polars drops the keys it finds none for, in both engines.
  #example("builtins/blocks/order.rs", "a_sort_whose_selectors_find_no_column_hands_the_frame_on_unchanged")
- *`top_k` keeps the `k` rows that are largest by `by`, largest first, and `bottom_k` the
  smallest, smallest first.* A frame of fewer rows comes whole, sorted.
  #example("builtins/blocks/order.rs", "top_k_and_bottom_k_keep_the_rows_at_either_end_in_order")
- *`top_k` and `bottom_k` put nulls last, whatever `nulls_last` says:* Polars sets it itself.
  The options are still Polars' sort options whole, for `descending` and `maintain_order`.
  *Among rows equal in every key, which stay and in what order is up to the engine, unless
  `maintain_order` is on:* then the first of them stay, in the order they came.
  #example("builtins/blocks/order.rs", "top_k_and_bottom_k_put_nulls_last_whatever_nulls_last_says")
- *`descending` turns a key of `top_k` around, so that its smallest come first;* it is Python's
  `reverse`. The ten largest cars, the earliest `t` first among equal cars, are
  `{"k": 10, "by": [{"Column": "car"}, {"Column": "t"}], "options": {"descending": [false, true]}}`.
  #example("builtins/blocks/order.rs", "descending_turns_a_key_of_top_k_around_so_that_its_smallest_come_first")
- *`top_k` and `bottom_k` refuse a `by` with no key, and a `by` whose selectors find no
  column,* with which Polars would keep the first `k` rows unsorted, as `limit` does. The first is
  refused when the args are read, at stage `Args`; the second needs the columns, so the block
  refuses it when it plans, at stage `Plan`, and names the selectors in the text, such as
  `no column is found by cs.matches("^zzz$")`.
  #snip("../polaroid_builtins/src/blocks/order.rs", item("found"))
  #example("builtins/blocks/order.rs", "top_k_and_bottom_k_refuse_no_keys", "top_k_and_bottom_k_refuse_selectors_that_find_no_column_at_the_check")
- *`unique` drops duplicate rows: of each set of rows equal in `subset`, it keeps one, or none,
  as `keep_strategy` says.* With no subset every column is compared, and *an empty subset is
  refused:* the streaming engine of a run panics on it, and the engine in memory stops with an
  error.
  #example("builtins/blocks/unique.rs", "unique_with_no_subset_compares_every_column_and_refuses_an_empty_one")
- *A subset of selectors that find no column is refused at the check* for the same reason, by
  the same helper as `top_k`'s.
  #example("builtins/blocks/unique.rs", "unique_refuses_selectors_that_find_no_column_at_the_check")
- *`keep_strategy` keeps the first, the last, or none of each set of duplicates, and `Any` when
  left out,* any row of each, as Python's `keep="any"`. The rows that stay come in their order only
  when `maintain_order` is on.
  #example("builtins/blocks/unique.rs", "unique_keeps_the_first_or_the_last_of_each_duplicate_in_their_order_when_asked")
- *A subset may be an expression,* which Polars adds as a column for the comparison and drops
  after it.
  #example("builtins/blocks/unique.rs", "a_subset_of_unique_may_be_an_expression")
- *`limit` keeps the first `n` rows and `tail` the last, and both keep five when `n` is left
  out,* as Python's `head` and `tail` do; Polars' Rust has no default.
  #example("builtins/blocks/slices.rs", "limit_and_tail_keep_the_first_and_the_last_rows_and_five_when_n_is_left_out")
- *`slice` keeps `length` rows from the row at `offset` on, and a negative offset counts from
  the end:* -1 is the last row. *With no `length` it keeps every row from there,* as Python's
  `length=None`.
  #example("builtins/blocks/slices.rs", "slice_keeps_rows_from_an_offset_and_a_negative_offset_counts_from_the_end", "slice_with_no_length_keeps_every_row_from_the_offset_on")

*An option written beside `options` is refused at its own field:* `sort`'s `descending` and
`unique`'s `subset` are inside `options`, and so is what Python calls `reverse` of `top_k`.

#example("builtins/blocks.rs", "sort_unique_and_top_k_refuse_a_field_written_outside_options_at_that_field")

#{
  set par(justify: false)
  set text(size: 9pt)
  table(
    columns: (auto, 1fr),
    stroke: (x, y) => if y == 0 { (bottom: 0.6pt + faint) } else { (bottom: 0.3pt + faint.lighten(60%)) },
    inset: (x: 5pt, y: 4pt),
    table.header([*Python*], [*polaroid*]),
    [`sort("a", "b")`], [`"by": [{"Column": "a"}, {"Column": "b"}]`],
    [`descending=True`, `nulls_last=True`], [`"options": {"descending": [true], "nulls_last": [true]}`;
      a list of one is for every key, where Python asks for one entry per key],
    [`maintain_order`, `multithreaded` of `sort`], [the same names, inside `options`],
    [`top_k(k, by=.., reverse=True)`], [`"k"`, `"by"`, `"options": {"descending": [true]}`],
    [`unique(subset=.., keep="first")`], [`"options": {"subset": [..], "keep_strategy": "First"}`;
      `"Any"`, `"Last"`, `"None"`],
    [`maintain_order` of `unique`], [the same name, inside `options`],
    [`head(n)`, `limit(n)`], [`limit` with `"n"`],
  )
}

== Blocks of columns and shapes

`rename`, `drop`, `drop_nulls` and `with_row_index` are the blocks of columns; `unnest`,
`explode` and `unpivot`, which change the shape of a frame, the blocks of shapes. They take the
args of Python's calls of the same names. Each is one call to Polars.

*A list of columns is a list of expressions, each a column or a selector,* such as
`[{"Column": "a"}, {"Selector": {"Matches": "^tmp_.*$"}}]`, and Polars takes it as one selector.
*The block joins them as Python does: the columns by name in their order, then each selector
added.* So the columns come in the order given while the list names them all, and in the
frame's order once a selector is in it, since Polars' union of selectors keeps the frame's order.
*An expression that is neither is refused when the block plans (stage `Plan`), at its place in the
list,* with Polars' text.

#snip("../polaroid_builtins/src/blocks/selectors.rs", item("selector"))
#example("builtins/blocks/columns.rs", "a_list_of_columns_refuses_an_expression_that_is_no_column_or_selector_at_its_place")

- *`rename` renames each column that is a key of `mapping` to its value, all at once,* so two
  columns swap in one node. Rust's two lists of `existing` and `new` names are not the args.
  #example("builtins/blocks/columns.rs", "rename_takes_a_mapping_of_old_names_to_new_and_swaps_two_at_once")
- *`rename` and `drop` refuse a name the frame lacks, at the check, unless `strict` is off,* as
  in Python. The fault is Polars' at stage `Columns`: "not found: "zz" not found". `drop` passes
  `strict` into the selector of its names; a selector that finds nothing passes either way.
  #example("builtins/blocks/columns.rs", "rename_and_drop_refuse_a_name_the_frame_lacks_at_the_check_unless_strict_is_off")
- *A rename onto a name the frame has, or of two columns onto one name, is a fault of Polars at
  stage `Columns`:* "duplicate: column 'b' is duplicate".
  #example("builtins/blocks/columns.rs", "a_rename_onto_a_name_the_frame_has_is_a_fault_at_stage_columns")
- *`drop` removes the columns of its list, and takes selectors beside columns.*
  A selector that finds nothing drops nothing.
  #example("builtins/blocks/columns.rs", "drop_removes_the_columns_and_takes_selectors_beside_them")
- *`drop_nulls` drops each row with a null in a column of `subset`; with no subset it looks in
  every column, and with an empty one, or selectors that find nothing, in none,* as in Python.
  #example("builtins/blocks/columns.rs", "drop_nulls_looks_in_every_column_with_no_subset_and_in_none_with_an_empty_or_unfound_one")
- *`with_row_index` adds a first column, `index`, that numbers the rows from 0,* or from
  `offset`. A name the frame has is a fault of Polars at stage `Columns`.
  #example("builtins/blocks/columns.rs", "with_row_index_numbers_the_rows_in_a_first_column_named_index_from_zero")
- *`unnest` puts the fields of each struct column in its place; with no `columns` it unnests
  every struct column,* as Python's `cs.struct()`. `separator` puts the struct's name before each
  field's. An empty list, or selectors that find nothing, unnests no column.
  #example("builtins/blocks/shapes.rs", "unnest_puts_the_fields_of_a_struct_in_its_place_and_none_is_every_struct")
- *A field named like a column, or like a field of another struct, checks with one column of
  that name, and fails at the run* with Polars' "duplicate" error, in Python too. A `separator`
  keeps the names apart.
  #example("builtins/blocks/shapes.rs", "an_unnested_field_named_like_a_column_or_field_checks_as_one_and_fails_at_the_run")
- *`explode` makes a row of each element of its lists, and a null row of an empty list or a
  null,* as Python 1.43 and 1.44 do. Several columns explode together, and lists of unequal
  lengths in one row fail at the run.
  #example("builtins/blocks/shapes.rs", "explode_makes_a_row_of_each_element_and_a_null_row_of_a_null_or_an_empty_list")
- *`options` is Polars' `ExplodeOptions`, and a pipeline file writes only the flag it changes.*
  The type has no `Default`, so it is not `Filled`: the block fills the fields the pipeline file
  leaves out from both flags on, as `Filled` does.
  #snip("../polaroid_builtins/src/blocks/shapes.rs", item("exploding"))
  #example("builtins/blocks/shapes.rs", "explode_drops_an_empty_list_or_a_null_when_its_options_say_so_and_one_flag_may_be_left_out")
- *`explode` with no columns, or selectors that find none, is a fault of Polars at stage
  `Columns`:* "no columns provided in explode". Python stops on it the same way.
  #example("builtins/blocks/shapes.rs", "explode_with_no_columns_or_selectors_that_find_none_is_a_fault_of_polars_at_stage_columns")
- *`explode` of a column that is no list checks with the columns unchanged, and fails at the
  run* with "`explode` operation not supported for dtype `i64`", in Python too.
  #example("builtins/blocks/shapes.rs", "explode_of_a_column_that_is_no_list_checks_with_the_columns_unchanged_and_fails_at_the_run")
- *`unpivot` stacks the columns of `on` into rows: their names in `variable`, their values in
  `value`, beside the columns of `index`.* With no `on` it stacks every column not in `index`;
  an empty `on`, or selectors that find nothing, stacks none and leaves no rows, as in Python.
  The values of `on` take a type of them all: whole numbers and texts become texts.
  #example("builtins/blocks/shapes.rs", "unpivot_with_no_on_stacks_every_column_not_in_index_and_values_of_two_types_as_texts")
- *In a run, `unpivot` stacks each input row in turn,* its values of `on` in the order given, or
  in the frame's order once a selector is in `on`: a run streams, and Polars' streaming engine
  does so, in Python too. Python's default engine, in memory, stacks each column of `on` whole
  instead.
  #example("builtins/blocks/shapes.rs", "unpivot_stacks_each_row_in_turn_the_columns_of_on_as_given_or_in_the_frames_order")
- *`unpivot` refuses one name for the column of names and the column of values.* It is refused at
  `value_name`, or at `variable_name` where only that is given. Polars' check would show one column
  where the run makes two of one name, and fail or panic.
  #example("builtins/blocks/shapes.rs", "unpivot_refuses_one_name_for_the_column_of_names_and_the_column_of_values")
- *A name of `unpivot` that a column of `index` has is a fault of Polars at stage `Columns`.*
  #example("builtins/blocks/shapes.rs", "unpivot_names_that_an_index_column_has_are_a_fault_of_polars_at_stage_columns")
- *`unpivot` of columns with no common type, such as numbers and lists, is a panic of Polars,*
  caught at the check as a fault of the node at stage `Panic`; Python panics on them too.
  #example("builtins/blocks/shapes.rs", "unpivot_of_columns_with_no_common_type_is_a_panic_of_polars_caught_at_the_check")

*A list of columns written as texts, `["a"]`, is refused at the first text,* since a column is
an expression; `rename`'s `mapping` alone names columns by text.

#example("builtins/blocks.rs", "the_column_blocks_refuse_a_column_written_as_text_at_its_place_and_rename_takes_text")

#{
  set par(justify: false)
  set text(size: 9pt)
  table(
    columns: (auto, 1fr),
    stroke: (x, y) => if y == 0 { (bottom: 0.6pt + faint) } else { (bottom: 0.3pt + faint.lighten(60%)) },
    inset: (x: 5pt, y: 4pt),
    table.header([*Python*], [*polaroid*]),
    [`drop("a", cs.matches(..))`], [`"columns": [{"Column": "a"}, {"Selector": {"Matches": ..}}]`],
    [`rename(mapping, strict=..)`], [`"mapping"`, `"strict"`; a function of the names is not taken],
    [`drop(.., strict=False)`], [`"strict": false`],
    [`drop_nulls(subset=..)`], [`"subset"`],
    [`with_row_index(name, offset)`], [`"name"`, `"offset"`],
    [`unnest(columns, separator=..)`], [`"columns"`, `"separator"`],
    [`explode(columns, empty_as_null=.., keep_nulls=..)`], [`"columns"`, `"options":
      {"empty_as_null": .., "keep_nulls": ..}`],
    [`unpivot(on, index=.., variable_name=.., value_name=..)`], [the same names],
  )
}

== Blocks of windows <builtins-windows>

`rolling` and `group_by_dynamic` compute their `aggs` over windows, as `group_by` computes them
over groups. *A window is a stretch of the column `index_column`,* of datetimes, dates or
whole numbers: `rolling` lays one window at each row, ending at its value, and keeps as many rows as
came in; `group_by_dynamic` lays windows that start `every` apart and last `period`, and makes a
row of each. The keys of `group_by` give each group windows of its own, and come first.
`aggs` and `group_by` are lists of expressions, selectors among them, as in `group_by`, and
`aggs` may be empty: the keys and the index are then left alone. *A `period` much longer than
`every` puts each row into many windows,* and an aggregation that keeps the values, such as a
list, grows with them; the check cannot see the rows, and nothing is refused.

#snip("../polaroid_builtins/src/blocks/windows.rs", item("Rolling"))
#example("builtins/blocks/windows.rs", "rolling_sums_the_window_that_ends_at_each_row_with_its_own_value_unless_closed_says_not")
#example("builtins/blocks/windows.rs", "group_by_dynamic_sums_windows_that_start_every_and_last_a_period")
#example("builtins/blocks/windows.rs", "the_keys_of_group_by_give_each_group_windows_of_its_own")
#example("builtins/blocks/windows.rs", "with_no_aggs_a_window_block_gives_the_keys_and_the_index_alone")

*A length is Polars' text:* `1h30m`, `2d`, `1mo`, `1y`, with the units `ns`, `us`, `ms`, `s`, `m`,
`h`, `d`, `w`, `mo`, `q` and `y`, a leading `-` for a negative length, and `10i` for ten steps of
an index of whole numbers, not ten rows: over `0, 1, 2, 4`, a window of `3i` that ends at `4`
holds `2` and `4`.

#example("builtins/blocks/windows.rs", "a_length_of_steps_counts_steps_of_the_index_not_rows")

The
block reads each with Polars' own reader when it is checked and again when it plans. *Left out,
the lengths are Python's:* `group_by_dynamic`'s `period` is `every` and its `offset` is none;
`rolling`'s `offset` is minus `period`, so that a row's window ends at the row. Polars' Rust
default is one step for each, which Polars refuses on a column of datetimes.

- *A text Polars cannot read is refused at its field, with what a length looks like.* Polars reads
  an empty text as a length of zero, as Python does, so an empty `period` is refused and an empty
  `offset` means no offset.
- *A window of nothing or less, an `every` or a `period` of zero or below, is refused at its
  field,* in both blocks by one reader of a window's length. Without it, `group_by_dynamic`'s
  run stops with "duration cannot be zero" for an `every` of zero (Python's engine in memory
  panics on it, dividing by zero), with "'every' argument must be positive" for a negative one,
  makes no rows without a word for a `period` of zero, and panics with "boundary start must be
  smaller than stop" for a negative one; `rolling`'s run stops with "rolling window period should
  be strictly positive". The error for an `every` of zero holds for `start_by` `WindowBound`; with
  `DataPoint`, Polars' streaming windows never move on, and the run would not end [read in
  Polars' source code, not run]. A negative `offset` moves the windows back, and is taken.
  #example("builtins/blocks/lengths.rs", "a_length_polars_cannot_read_is_refused_at_its_field_and_an_empty_one_is_no_length")
  #example("builtins/blocks/lengths.rs", "a_window_of_nothing_or_less_is_refused_at_its_field_and_a_negative_offset_is_taken")
- *A length that does not fit the index is refused when the block plans (stage `Plan`),* with
  Polars' own text at its field: a length of time over whole numbers, or of steps over datetimes.
  Polars itself finds it only at the run; the block calls Polars' own check of lengths on the type
  the check knows. `rolling` takes an index of `Int32`, `Int64`, `UInt32`, `UInt64`, `Date` or
  `Datetime`, `group_by_dynamic` the same but the unsigned ones. *Another type stops at the check
  where the lengths do not fit it,* such as text, at the first length, *or else at the run with
  Polars' text,* such as `UInt32` under `group_by_dynamic`, or `Time` and `Duration` under both.
  #example("builtins/blocks/lengths.rs", "a_length_not_fitting_the_index_is_refused_at_the_plan_and_some_index_types_stop_the_run")
- *`index_column` is an expression,* as Polars and Python take it: one that is not a plain column
  is added as a column of its name first, as Polars does. *An expression Polars cannot type is
  refused at `index_column` when the block plans (stage `Plan`);* Polars would unwrap it and panic.
  #example("builtins/blocks/lengths.rs", "an_index_column_may_be_an_expression_and_one_polars_cannot_find_is_refused_at_it")
- *The datetimes and dates take lengths of time:* windows of a day group a column of datetimes
  and one of dates alike.
  #example("builtins/blocks/windows.rs", "group_by_dynamic_with_no_offset_groups_a_column_of_times_and_of_dates")
- *An aggregation named like the index, or like a bound when `include_boundaries` is on, is
  refused when the block plans (stage `Plan`), at its place in `aggs`:* "the window makes a column
  \`t\` already: give this aggregation another name with an alias". Polars' check would show one
  column of that name, and its run makes two: a panic in polaroid's build, two columns of one
  name in Python's. An aggregation named like a key is Polars' own fault at the check.
  #example("builtins/blocks/lengths.rs", "an_aggregation_named_like_the_index_or_a_bound_is_refused_at_its_place_in_aggs")

*The ends of a window are `closed`:* `"Left"`, `"Right"`, `"Both"` or `"None"`, Python's name and
Polars' values. *Left out, `rolling` takes `Right`, so a row's own value is in its window,* as in
Python; Polars' Rust default is `Left`, which leaves it out and would change
every sum without a word. `group_by_dynamic` takes `Left`, a window's start in it and its end
not, as Python and Rust both do. Each default is written out in the block, not read from Polars,
so an upgrade cannot move it, and has its row in the table of defaults (@builtins-python).

`label`, `start_by` and `include_boundaries` of `group_by_dynamic` are Polars' own:

- *`label` gives each window the value of its start (`Left`), its end (`Right`), or its first
  row (`DataPoint`).*
  #example("builtins/blocks/windows.rs", "label_gives_each_window_its_start_its_end_or_its_first_rows_value")
- *`start_by` starts the first window at a multiple of `every` (`WindowBound`), or at the first
  row (`DataPoint`);* a weekday starts windows of weeks on that day.
  #example("builtins/blocks/windows.rs", "start_by_starts_the_first_window_at_a_multiple_of_every_or_at_the_first_row")
- *`include_boundaries` adds the bounds of each window as two columns before the index,*
  `_lower_boundary` and `_upper_boundary`, after the keys, and the check finds them. *Over an
  index of dates, the check gives the bounds as dates and the run as datetimes:* Polars' own,
  in Python 1.43 and 1.44 too, and fixed in Python 2.1.
  #example("builtins/blocks/windows.rs", "include_boundaries_adds_the_bounds_of_each_window_before_the_index_and_the_check_finds_them")
  #example("builtins/blocks/unchecked.rs", "the_bounds_of_windows_over_dates_are_dates_at_the_check_and_datetimes_at_the_run")

*The frame must be sorted by `index_column`, within each group of keys, and the index may hold no
null:* the check reads no rows, so it cannot see either, and a run stops on both. A null stops it
with Polars' text. With keys, Polars checks the order within each key and stops with "input data
is not sorted". Without keys, Polars' streaming engine, which a run uses, checks too little: it
never checks the order of `group_by_dynamic`, and checks `rolling` within one input but not
across the seam of a `concat`, so both would give wrong rows without a word (Python 1.43, 1.44
and 2.1 alike). *So polaroid adds a filter of its own to the plan of a block without keys, and
the run stops where the index goes down:* "\`t\` goes down here: sort the frame by it before
\`rolling\`". `explain` shows the filter in front of the window,
`((col("t") >= col("t").cum_max())).fill_null([true]).map()`, where `map` is polaroid's
function; it keeps every row, streams, and costs about 4 milliseconds per million rows. Sorted
rows pass with their order unchanged, and a `sort` before the block keeps a run right.

#example("builtins/blocks/unchecked.rs", "group_by_dynamic_without_keys_over_an_unsorted_index_stops_the_run")
#example("builtins/blocks/unchecked.rs", "a_window_block_over_two_sorted_frames_stacked_by_concat_stops_the_run_at_the_seam", "a_part_read_by_a_window_block_and_by_a_writer_is_computed_once")
#example("builtins/blocks/unchecked.rs", "a_sorted_index_passes_polaroids_filter_with_its_rows_and_their_order_unchanged")
#example("builtins/blocks/unchecked.rs", "with_keys_polars_stops_on_an_index_unsorted_in_a_key_and_passes_one_sorted_in_each", "a_null_in_the_index_of_a_window_block_stops_the_run_with_polars_text")

*`index_column` is an expression,* and a name written as text, `"t"`, is refused there.

#example("builtins/blocks.rs", "a_window_block_refuses_an_index_column_written_as_text")

#{
  set par(justify: false)
  set text(size: 9pt)
  table(
    columns: (auto, 1fr),
    stroke: (x, y) => if y == 0 { (bottom: 0.6pt + faint) } else { (bottom: 0.3pt + faint.lighten(60%)) },
    inset: (x: 5pt, y: 4pt),
    table.header([*Python*], [*polaroid*]),
    [`rolling(index_column, period=.., offset=.., closed=.., group_by=..)`], [the same names;
      `"aggs"` for the expressions of `.agg(..)`],
    [`group_by_dynamic(index_column, every=.., period=.., offset=.., ..)`], [the same names],
    [`"1h"`, a `timedelta`], [`"1h"` alone],
    [`closed="right"`], [`"closed": "Right"`],
    [`label="datapoint"`], [`"label": "DataPoint"`],
    [`start_by="window"`, `"datapoint"`, `"monday"`], [`"WindowBound"`, `"DataPoint"`, `"Monday"`],
  )
}

== Pivot

`pivot` turns the values of one column, `on`, into columns of their own: a column of each value
of `on_columns`, filled from the columns of `values`, with a row for each value of the columns of
`index`. It is one call to Polars' lazy `pivot`.

#snip("../polaroid_builtins/src/blocks/pivot.rs", item("Pivot"))

*`on_columns` is required, since a check reads no rows:* the columns a pivot makes are the values
of `on`, which only the rows hold. Polars' lazy pivot takes them as an argument for that reason,
and so does Python's lazy pivot; Python's eager `DataFrame.pivot` reads the rows first. The
window does not fill the list: it is written in the file.

- *A column of each value of `on_columns`, in their order; rows of other values are left out.*
  An empty list makes the columns of `index` alone, as in Python.
  #example("builtins/blocks/pivot.rs", "pivot_makes_a_column_of_each_value_of_on_columns_in_their_order_and_leaves_out_the_rest")
- *The values are plain JSON, as Python takes them,* `["damaged wheel", "axle mate"]` or
  `[20, 10]`, typed by the core's one rule for plain values, as a `table` types a column: a list of
  values of two types is refused at `on_columns` when the block plans (stage `Plan`), and `[1, 2.5]`
  is read as floats where Python refuses it. A null makes the column `null`, of the rows where `on`
  is null.
  #example("builtins/blocks/pivot.rs", "on_columns_are_plain_values_of_one_type_and_a_null_names_the_rows_where_on_is_null")
- *A value is of `on`'s kind: a flag over flags, a number over numbers, a text over texts,* and
  a text also over categoricals and enums. A value of another kind is refused at its place in
  `on_columns` when the block plans (stage `Plan`), with both kinds in words: "\`true\` is a flag
  and \`on\` is a number column". Polars would compare the two types, and Python with it, which
  is a fault at the check or at the run for some pairs and a cast without a word for others: a
  flag over numbers would be 1 or 0, and a flag over texts would match nothing.
  #example("builtins/blocks/pivot/kinds.rs", "a_flag_over_numbers_is_refused_at_its_place_in_on_columns", "a_flag_over_texts_is_refused", "a_flag_over_dates_is_refused")
  #example("builtins/blocks/pivot/kinds.rs", "a_number_over_flags_is_refused", "a_number_over_texts_is_refused", "a_float_over_dates_or_datetimes_is_refused")
  #example("builtins/blocks/pivot/kinds.rs", "a_text_over_flags_is_refused", "a_text_over_numbers_is_refused", "a_text_over_dates_or_datetimes_is_refused")
  #example("builtins/blocks/pivot/kinds.rs", "a_flag_over_flags_takes_the_rows_of_that_flag")
- *A selector in `on` is checked by its first column;* a selector of several columns, of one kind
  or of two, is refused there or is Polars' fault at the check (see `on` below).
  #example("builtins/blocks/pivot/kinds.rs", "a_selector_in_on_is_checked_by_its_first_column_and_two_columns_stay_polars_fault")
- *A whole number over a date, a datetime, a duration or a time is the one reading across kinds:*
  it counts days from 1970 under dates and the column's own unit under the others, so `19723`
  takes the rows of 2024-01-01 under dates, and `1704067200000000` those of 2024-01-01 under
  datetimes in µs; the column is named `19723`. Over a datetime with a time zone the count is in
  UTC, so `1704067200000000` takes 2024-01-01 at 01:00 in Amsterdam. Plain JSON has no date, and a
  text is refused since the order of day and month in it is unclear. A float over these is
  refused, at the first float of a list that has whole numbers too. A `with_columns` that casts
  `on` to text first gives readable names.
  #example("builtins/blocks/pivot/kinds.rs", "a_whole_number_over_dates_counts_days_and_over_datetimes_the_columns_own_unit_in_utc", "a_float_among_whole_numbers_over_dates_is_refused_at_its_own_place")
  #example("builtins/blocks/pivot/kinds.rs", "a_text_over_categoricals_or_enums_and_a_whole_number_over_durations_or_times_find_their_rows")
- *A float over a column of 32-bit floats is read in that width,* so `0.1` takes the rows of the
  32-bit `0.1`, which it would miss as a 64-bit float. A value that matches nothing makes a
  column of nulls. *A whole number over whole numbers is compared exactly,* also past 2#super[53]
  over a `u64` column, where Polars would compare both as 64-bit floats and take the neighbour too.
  #example("builtins/blocks/pivot/kinds.rs", "a_float_over_a_32_bit_float_column_is_read_in_that_width", "a_whole_number_over_whole_numbers_is_compared_exactly_also_past_2_to_the_53_over_u64")
- *With several columns of `values`, each new column is named after its values column, the
  `separator` and the value:* `n_20`. With one, after the value alone, unless `column_naming` is
  `Combine`.
  #example("builtins/blocks/pivot.rs", "several_values_name_each_column_after_its_values_column_the_separator_and_the_value")
- *`index` or `values` left out is every other column,* not in `on` and not in the other list,
  as in Python. *Both left out are refused,* as Python refuses them.
  #example("builtins/blocks/pivot.rs", "index_or_values_left_out_is_every_other_column_and_both_left_out_are_refused")
- *Without `aggregate_function`, a cell takes one value, and a cell of several fails at the run*
  with Polars' "aggregation 'item' expected no or a single value, got 2 values", as in Python:
  no value is dropped without a word.
  #example("builtins/blocks/pivot.rs", "without_an_aggregate_function_a_cell_of_several_values_fails_at_the_run")
- *`aggregate_function` is an expression over `element()`,* the values of one cell, such as
  `{"Agg": {"Sum": "Element"}}`. Python's names, `"sum"` or `"first"`, are not taken. An
  expression that names a column is Polars' fault at the check.
  #example("builtins/blocks/pivot.rs", "an_aggregate_function_is_an_expression_over_element_and_names_no_column")
- *`maintain_order` keeps the rows in the order their index first appears;* left out, it is off,
  as in Python's lazy pivot, and the rows have no promised order.
  #example("builtins/blocks/pivot.rs", "maintain_order_keeps_the_rows_in_the_order_their_index_first_appears")
- *Two columns of one name are Polars' fault at the check, "duplicate":* a value named like a
  column of `index`, a value twice, or two values that print the same, such as `20` and `20.0`,
  both floats to the core, or two names that meet through the separator: the values columns `a`
  and `a_` with the values `_b` and `b` both make `a__b`. Python gives the same faults.
  #example("builtins/blocks/pivot.rs", "a_value_twice_or_named_like_an_index_column_is_a_fault_of_polars_at_the_check")
- *`on` is one column.* An expression that is no column is refused at `on` when the block plans
  (stage `Plan`); a selector of several columns is Polars' fault at the check, since Polars then
  wants a value for each of them. Several columns in `on`, as Python takes them, are not built.
  #example("builtins/blocks/pivot.rs", "on_is_one_column_so_an_expression_is_refused_at_on_and_two_columns_fail_the_check")

The defaults are Python's, written in the block, each with its row in the table of defaults:
`maintain_order` off, `separator` `_`, `column_naming` `Auto`. An `on` written as text and an
`aggregate_function` given by name are refused, each at its field.

#example("builtins/blocks.rs", "pivot_refuses_on_written_as_text_and_an_aggregate_function_given_by_name")

#{
  set par(justify: false)
  set text(size: 9pt)
  table(
    columns: (auto, 1fr),
    stroke: (x, y) => if y == 0 { (bottom: 0.6pt + faint) } else { (bottom: 0.3pt + faint.lighten(60%)) },
    inset: (x: 5pt, y: 4pt),
    table.header([*Python*], [*polaroid*]),
    [`pivot("kind", on_columns=[20, 10], ..)`], [`"on": {"Column": "kind"}`, `"on_columns": [20, 10]`],
    [`on=["a", "b"]`], [not built: one column],
    [`index=..`, `values=..`], [the same names, as lists of columns and selectors],
    [`aggregate_function="sum"`], [`{"Agg": {"Sum": "Element"}}`],
    [`"first"`, `"last"`, `"mean"`, `"median"`], [`{"Agg": {"First": "Element"}}`, and so
      `Last`, `Mean`, `Median`],
    [`"min"`, `"max"`], [`{"Agg": {"Min": {"input": "Element", "propagate_nans": false}}}`, and
      so `Max`],
    [`"len"`], [`{"Agg": {"Count": {"input": "Element", "include_nulls": true}}}`],
    [`"item"`], [`{"Agg": {"Item": {"input": "Element", "allow_empty": false}}}`; left out, the
      same with `allow_empty` true],
    [`maintain_order`, `separator`], [the same names],
    [`column_naming="combine"`], [`"column_naming": "Combine"`],
  )
}

== Blocks that write a file

`write_csv` and `write_parquet` are sinks. *A sink names its file and Polars' format; the runner
opens the file in the output directory, and Polars writes the rows into it as they arrive,* so a
frame larger than memory is written too (@run). Each takes `path`, the file inside the output
directory, as Python's `sink_csv` and `sink_parquet` do, and Polars' own options type whole, in
`Filled`. *A sink hands its frame on,* so a node may read the rows a sink writes. A check writes
nothing; `polaroid run` writes both into the file's output directory (@cli).

#snip("../polaroid_builtins/src/blocks/sinks.rs", item("WriteCsv"))

- *`write_csv` writes its frame with Python's defaults and hands the frame on:* a header, `,`
  between the fields, `"` around a field only where one is needed. `{"path": "cars.csv"}` is a
  whole node.
  #example("builtins/blocks/sinks/csv.rs", "write_csv_writes_its_frame_with_pythons_defaults_and_hands_the_frame_on")
- *A separator and a quote are characters, as in Python* (below): a file with `;` between its
  fields is `{"path": "eu/cars.csv", "options": {"serialize_options": {"separator": ";"}}}`.
  #example("builtins/blocks/sinks/csv.rs", "a_separator_and_a_quote_are_written_as_characters_as_in_python")
- *`check_extension` is on, and refuses a path that does not fit the compression, as Polars
  does:* a file compressed with gzip ends in `.gz`, one compressed with zstd in `.zst`, and a file
  that is not compressed in none of `.gz`, `.zst`, `.zstd`. A path with no extension passes, as
  in Polars. Polars checks this only for a path it opens itself, and the runner hands it an open
  file, so the block checks it in `valid`.
  #example("builtins/blocks/sinks/csv.rs", "check_extension_refuses_a_path_that_does_not_fit_the_compression_unless_it_is_off")
- *A CSV file is compressed as Polars' `ExternalCompression` says,* and reads back as the plain
  file does: `{"compression": {"Gzip": {"level": null}}}`, or `{"Zstd": {"level": null}}`.
  `polaroid_builtins` turns on Polars' feature `decompress` for this, which also lets Polars read
  such files.
  #example("builtins/blocks/sinks/csv.rs", "a_csv_file_compressed_with_gzip_or_zstd_reads_back_as_the_plain_file_does")
- *A column that Polars cannot write into CSV is refused at the check, with its name and the first
  line of Polars' reason:* a list, a struct, or bytes. Polars finds it only when it writes, in an
  error that names no node; `plan` asks Polars' own writer of CSV to write a row of nulls of each
  column, which reads no row of the frame. *The type is refused, also for a frame that would have
  no rows,* where Polars writes only the header.
  #example("builtins/blocks/sinks/csv.rs", "a_column_that_polars_cannot_write_into_csv_is_refused_at_the_check_with_its_name")
- *A date, time or datetime format that Polars cannot use is refused at the check by the same
  trial,* named with the first column it applies to; Polars' reason names the format.
  #example("builtins/blocks/sinks/csv.rs", "a_date_format_that_polars_cannot_use_is_refused_at_the_check_by_the_same_trial")
- *`write_parquet` writes a file that reads back the same,* with Python's defaults: compressed
  with zstd, with the statistics min, max and nulls of each column and no count of distinct values.
  #example("builtins/blocks/sinks/parquet.rs", "write_parquet_writes_a_file_that_reads_back_the_same_with_zstd_and_statistics")
- *The options of Parquet reach the file:* `{"row_group_size": 1}` writes a row group for each
  row, `"Snappy"` its codec, and `key_value_metadata` its pairs.
  #example("builtins/blocks/sinks/parquet.rs", "the_options_of_parquet_reach_the_file")
- *A gzip level above 9 is refused at the check, by both sinks.* Polars hands it to gzip, which
  crashes in the middle of the run, in a fault that names no node, and in direct mode (@run,
  "Writing aside, then swapping") after the earlier file is deleted. *A zstd or brotli level out
  of range is not refused:* Polars takes the nearest level it has, where Python refuses one for Parquet and takes it for CSV.
  #example("builtins/blocks/sinks/csv.rs", "a_gzip_level_above_9_is_refused_at_the_check_by_both_sinks")
- *Two values far out of range are not refused:* a `float_precision` above 65535 digits and a
  `row_group_size` above 4294967295 rows. Reading Polars, each is a panic at the run, and so a
  fault.

Python's `sink_csv` and `sink_parquet` are these two nodes; the options keep Polars' names.

#{
  set par(justify: false)
  set text(size: 9pt)
  table(
    columns: (auto, 1fr),
    stroke: (x, y) => if y == 0 { (bottom: 0.6pt + faint) } else { (bottom: 0.3pt + faint.lighten(60%)) },
    inset: (x: 5pt, y: 4pt),
    table.header([*Python*], [*polaroid*]),
    [`lf.sink_csv(path, ..)`], [a `write_csv` node with `"path"` and `"options"`],
    [`separator=";"`, `quote_char="'"`], [`"serialize_options": {"separator": ";", "quote_char": "'"}`],
    [`null_value="NA"`], [`"serialize_options": {"null": "NA"}`],
    [`quote_style="always"`], [`"serialize_options": {"quote_style": "Always"}`; `"Necessary"`,
      `"NonNumeric"`, `"Never"`],
    [`line_terminator`, `date_format`, `time_format`, `datetime_format`, `float_scientific`,
      `float_precision`, `decimal_comma`], [the same names, inside `serialize_options`],
    [`include_bom`, `include_header`, `batch_size`, `check_extension`], [the same names, inside
      `options`],
    [`compression="gzip", compression_level=6`], [`"compression": {"Gzip": {"level": 6}}`;
      `"Uncompressed"`, `{"Zstd": {"level": null}}`],
    [`lf.sink_parquet(path, ..)`], [a `write_parquet` node with `"path"` and `"options"`],
    [`compression="zstd", compression_level=10`], [`"compression": {"Zstd": 10}`; `"Uncompressed"`,
      `"Snappy"`, `{"Gzip": 6}`, `{"Brotli": 5}`, `"Lz4Raw"` for `"lz4"`],
    [`statistics=True`; `"full"`], [`"statistics"` with `min_value`, `max_value`, `null_count` on;
      `{"distinct_count": true}` for `"full"`],
    [`row_group_size`, `data_page_size`], [the same names, inside `options`],
    [`metadata={"k": "v"}`], [`"key_value_metadata": {"Static": [["k", "v"]]}`],
    [`maintain_order`, `mkdir`], [not offered: the order of the rows stays, and the runner makes the
      directories of a path],
  )
}

== A file for each row

`write_files` is polaroid's own block, and Python has no counterpart: *it writes a file for each
row into a directory of its own,* such as the picture a plot made. `directory` is its target, a
relative path inside the output directory; the check refuses one that is not, as for every target
(@core).
`name` is the path of each file inside that directory without its extension, as text, `/`
between its directories; `content` is its bytes or its text; and `extension` its extension, with
or without its dot. Each is a Polars expression, so a name made of parts is `concat_str` or
`format`, as in Python, and a number is named as Polars casts it to text. *It hands its frame on
unchanged,* as a sink does, with no column of the paths: a reader that needs them makes them from
the same expressions, but for an extension the bytes told.

#snip("../polaroid_builtins/src/blocks/files.rs", item("WriteFiles"))

`{"directory": "figures", "name": {"Column": "car"}, "content": {"Column": "plot"}}` writes
`figures/M1.png` for a row whose `car` is `M1` and whose `plot` is a PNG picture.

- *Each row gets a file at the path its name gives, with the bytes of its content,* and a row
  whose content is null gets none. Text is written as its UTF-8 bytes.
  #example("builtins/blocks/files.rs", "write_files_writes_a_file_for_each_row_named_by_name_with_the_bytes_of_content")
  #example("builtins/blocks/files.rs", "write_files_hands_its_frame_on_unchanged")
- *The directory is a target inside the output directory, and a run replaces it whole* (@run):
  anything in the directory that this run does not write is gone, also a file a person put there.
  In direct mode the earlier directory is deleted before `write` is called, so a refusal leaves it
  empty or with the files made so far.
  #example("builtins/blocks/files.rs", "its_directory_is_a_relative_target_inside_the_output_directory")
  #example("builtins/blocks/files.rs", "a_second_run_replaces_the_first_ones_files_and_leaves_none_of_them_behind")
- *An empty frame writes an empty directory,* since the runner makes the target in any case.
  #example("builtins/blocks/files.rs", "an_empty_frame_writes_an_empty_directory")
- *Every path is worked out before the first file is made, so a refusal of the block makes no
  file.* No two rows write one file, or a file where another row puts a directory, in letter case
  or not, as the core compares targets: "rows 0 and 2 write \`a.txt\`, in letter case or not",
  and for `x` and `x.txt/y` "rows 0 and 1 write \`x.txt\` as a file and as a directory, in letter
  case or not". Two directories that differ only in letter case are allowed: two on Linux, one
  on Windows.
  #example("builtins/blocks/files/names.rs", "two_rows_with_one_name_are_refused_with_both_rows_named_and_nothing_is_written")
  #example("builtins/blocks/files/names.rs", "a_file_where_another_row_puts_a_directory_is_refused_with_both_rows_before_any_file")
- *A path cannot leave the block's directory.* It is cut into names at `/` and at `\`, as the
  runner cuts a target, and each name must be one that Windows allows, the strictest platform,
  as the crate `sanitize-filename` checks them: not empty, not `.` or `..`, none of
  `< > : " | ? *` and no control character, no dot or space at its end, no name Windows keeps for
  itself such as `con` or `con.txt`, and at most 255 bytes with its extension. So an absolute
  name, a `..`, a drive and a time such as `12:30` are refused at `/name` with the row and the
  name that failed: "\`12:30.txt\` is no name of a file on Windows, whose rules polaroid keeps on
  every platform". The runner's `Directory` refuses them once more. A name that ends in `/` is
  refused, as it names no file.
  #example("builtins/blocks/files/names.rs", "a_name_with_a_separator_or_a_dotdot_cannot_leave_the_blocks_directory")
- *An extension is refused at `/extension` when `x.` with it is no name,* so it has no `/`, is
  not empty and does not end in a dot; `con` is allowed, since Windows keeps only the part before
  the first dot.
  #example("builtins/blocks/files/names.rs", "a_bad_extension_is_refused_at_extension_and_a_device_name_is_one_only_before_the_dot")
- *A null name or a null extension is refused with its row,* where a null content means no file.
  #example("builtins/blocks/files/names.rs", "a_null_name_or_extension_is_refused_and_a_row_without_content_has_no_file")
- *Without an extension the bytes tell it,* by the crate `file-format`: PNG, SVG and the other
  kinds it knows. Bytes it cannot tell, plain text and an empty file are refused at `/extension`
  with the row: "the bytes do not tell the kind of the file: give an extension".
  #example("builtins/blocks/files/names.rs", "without_an_extension_the_bytes_tell_it_and_bytes_that_tell_none_are_refused")
- *A check reads no row and writes nothing,* and a content that is neither bytes nor text is
  refused at the check: "a file has bytes or text, and the content is i64".
  #example("builtins/blocks/files.rs", "a_check_reads_no_row_writes_nothing_and_refuses_a_content_of_another_type")

*Its rows reach the disk after the last collect of the run.* The streaming engine computes the
frame batch by batch, as for every plan of the run, and the runner gathers the rows into one
frame, since the core calls a `WriteFiles` once with all its rows (@core). So the whole frame is
in memory while the files are written, beside any kept frame the run holds (@run); a `select` above
keeps only what the files need. The block then evaluates `name`, `content` and `extension` together
over those rows, as one `select`, works out every path, and writes the files in the order of the
rows, one at a time: at most one file is open.

== The methods of an expression <builtins-methods>

*A method is how one kind of Polars' node reads as a call, as Python writes it:*
`pl.col("a").list.contains("x")` is the node Polars' `.list().contains(..)` makes. The table of
methods is data with a lookup both ways: a method makes the node of a new call on a receiver, and
a node finds the one method it is a call of. It is a view over the JSON a file stores, and never
stored itself. It is the ground under the chains of the window: the crate `polaroid_chain` reads
an expression as its calls against this table and writes it on one line (@chain), and the window
draws it (@gui).

#snip("../polaroid_builtins/src/methods.rs", item("Method", body: false), item("Arg", body: false), item("Methods", body: false))

*Each method is made by calling Polars' Rust method once, on columns whose names mark the
receiver and each input.* A row names the method, its inputs and how the payload of its node
gives the options, and calls the Rust method with Python's defaults. The JSON of the expression
the call returns is the method: each marked place is an argument's slot, and the parts of the
payload that hold no slot are its options. A row for a kind of expression that this build of
Polars lacks does not compile. An input `*x` is a list of any length, `?x` may be left
out, a default can be given to an input, and a field beside the kind, as the seed of `shuffle`,
is an option too. The rows are a table read across, which `cargo fmt` leaves as written: most
take a line, and a row that gives a default, a field beside its kind or a long call takes a few.

#snip("../polaroid_builtins/src/methods/rows/list.rs", part("let list = Namespace", end: "\"contains\""))

- *A method's node is what Polars builds, Polars reads it back unchanged, and no other method
  reads it.* Taken apart at the method's places and put back into a new call, it is the same
  node. An argument is put at its place; one that a new call leaves out has no place there yet:
  an input that may be left out is added at the end of its list, and a kernel's kwarg into
  `kwargs`.
  #example("builtins/methods/calls.rs", "every_method_makes_a_node_that_polars_reads_back_unchanged_and_no_other_method_reads")
  #example("builtins/methods/calls.rs", "a_node_taken_apart_at_its_methods_pointers_and_put_back_together_is_the_same_node")
  #example("builtins/methods/builds.rs", "a_call_is_the_node_polars_builds")
- *An input that may be left out is read given or not,* and is the last of its list.
  #example("builtins/methods/builds.rs", "an_input_that_may_be_left_out_is_read_given_or_not")
- *Arguments are written by name,* as Python's keywords. A method's order is its inputs, then the
  fields of its payload, which is not always Python's: `str.strptime` has `ambiguous` first. An
  option is named by the field of Polars' payload, not by Python's keyword: `options` of `cast`,
  the rolling methods and `rank`, `delimiter` for Python's `separator`, `probs` for `quantiles`.
- *A chain reads from its last call back to its root,* each call's receiver the call before it.
  #example("builtins/methods/chains.rs", "a_chain_reads_from_its_last_call_back_to_its_root")
- *A new call computes what Python's call computes with its defaults,* where Rust's differ:
  `rank` ranks ties by their average, a rolling window of rows is null until it is full, its rank,
  kurtosis, skew and deviation take Python's parameters, `ewm_mean` and the others keep nulls,
  `is_sorted` asks for ascending order, `ddof` is 1, and `shift` and `diff` move by one. Where
  Python has no default, as for `str.head`'s `n`, a new call has a value that runs, here 5. Each
  row's new call was compared as JSON with py-polars 1.43.2's call at its defaults, on
  2026-12-08: of the 202 whose Python call needs no argument, 198 make Python's node, and
  `and_`, `or_`, `clip` and `dt.is_business_day` differ as Python's call without arguments makes
  another node.
  #example("builtins/methods/defaults.rs", "a_new_call_starts_from_pythons_defaults")
- *Names are Python's,* `ge`, `floordiv`, `and_`, `not_`, `struct`, with inputs in Python's
  order, as `top_k_by(by, k)` and `arctan2(y, x)` without receiver. Rust's name stays where one
  Python method makes two kinds of node: `sample_n` and `sample_frac` are Python's `sample`,
  `clip_min` and `clip_max` its `clip`, `fill_null_with_strategy` its `fill_null(strategy=..)`,
  `shift_and_fill` its `shift(fill_value=..)`, `first_non_null` its `first(ignore_nulls=True)`.
- *A reference is no method, and stands wherever a receiver or an argument does:* the call
  around `$x`, `@limit` or `{"$value": ..}` is read as any other.
  #example("builtins/methods/chains.rs", "a_reference_is_no_method_and_may_stand_wherever_a_receiver_or_an_argument_does")
- *A name under a literal is that name, and no call of `pl.lit`,* so a value reads the same
  where an expression is taken as where plain JSON is (@core).
  #example("builtins/methods/chains.rs", "a_name_under_a_literal_is_that_name_and_no_call_of_lit")
- *Each argument is a part of the node in Polars' schema of an expression,* its schema with it:
  a receiver and an input are an expression, an option is a part of the payload or a field
  beside the kind. A name is one method with a receiver and one without at most.
  #example("builtins/methods/schemas.rs", "every_receiver_and_input_of_a_method_is_an_expression_in_polars_schema")
  #example("builtins/methods/schemas.rs", "every_option_of_a_method_is_a_part_of_its_node_in_polars_schema")
  #example("builtins/methods/schemas.rs", "a_field_beside_the_kind_of_a_node_is_an_option_of_its_method")
  #example("builtins/methods/schemas.rs", "every_name_in_a_namespace_is_one_method_with_a_receiver_and_one_without_at_most")
- *A method reads as its name after its namespace, and a function after `pl` where it has
  none:* `gt`, `str.len_chars`, `pl.col`, `cs.all`. It is what a method is picked by, and what
  tells it from every other that is called the same way.
  #example("builtins/methods/schemas.rs", "a_method_reads_as_its_name_after_its_namespace_and_a_function_after_pl_where_it_has_none")
- *A row that cannot be made is a programmer's mistake:* making the table panics with every
  such row and why, as a registry panics at a mistake in a block.
- *Nine rows build their node whole,* since their Rust function adds an alias or there is none:
  `field`, the six selectors of `cs`, `repeat` and `datetime`. Each is still checked as every row is.

*Every kind of node Polars has is a method, or is listed with its reason.* The test walks Polars'
schema from the root: at every enum a method or a listed kind names, each variant is read by a
method, listed, or told apart by an enum further in. So a variant Polars adds is found, and the
list of the kinds that are not methods is what an upgrade checks first.

#example("builtins/methods.rs", "every_kind_of_expression_polars_has_is_a_method_or_is_listed_with_its_reason")

#snip("builtins/methods.rs", item("OTHERS"))

*A kernel of a plugin is a method too,* made by `Methods::new` from the table of kernels the
caller has (@core): a call with no receiver in the namespace of its plugin, `utils.agg_lists(..)`,
each of its inputs an argument at `/inputs/<row>`, `null` in a new call, and each kwarg of its
schema an option at `/kwargs/<name>`, one the schema does not require one that may be left out. A
kwarg's schema carries the `$defs` of the kwargs schema, so a `$ref` such as `#/$defs/Aggregation`
is found in it; Polars' own rows refer to the defs of Polars' schema of an expression. A kernel's
call is read by the name it calls, whatever its inputs and kwargs, and a kernel the table does not
have, or one of a refused plugin, is no method. The built-in methods come first and are the same
whatever kernels are added.

#snip("../polaroid_builtins/src/methods.rs", item("new"), item("with"))

The window holds no table of kernels, only what a worker told of them, so `with` makes the
same table from each name and what its kernel takes.

- *A kernel is a method in the namespace of its plugin, with its inputs and its kwargs by name.*
  #example("builtins/methods/kernels.rs", "a_kernel_is_a_method_in_the_namespace_of_its_plugin_with_its_inputs_and_its_kwargs_by_name")
  #example("builtins/methods/kernels.rs", "a_kwargs_schema_carries_the_defs_it_refers_to")
- *A kernel's call is read by its name.*
  #example("builtins/methods/kernels.rs", "a_kernel_call_is_read_by_its_name_whatever_its_inputs_and_kwargs")

*A method says what Polars says of it.* The table of that has
a row for each method Python has under its name, with the first paragraph of its
docstring at py-polars' tag `rs-0.55.2` and a sentence for each of its parameters. It is not
edited by hand, and its lines are as long as what they hold. A row is found by namespace, name
and whether it is of the function or of the method; a kernel has none, whatever its name.

#snip("../polaroid_builtins/src/methods/docs.rs", item("Doc"), item("arg"), item("doc"))

- *A method says what Polars says of it, and of each argument by its name in Python.*
  #example("builtins/methods/docs.rs", "a_method_says_what_polars_says_of_it_and_of_each_argument_by_its_name_in_python")
- *A function and a method of one name each say their own.*
  #example("builtins/methods/docs.rs", "a_function_and_a_method_of_one_name_each_say_their_own")
- *A kernel, and what Python names otherwise, say nothing:* 27 of the 418 methods.
  #snip("builtins/methods/docs.rs", item("SILENT"))
  #example("builtins/methods/docs.rs", "a_kernel_and_what_python_names_otherwise_say_nothing")
  #example("builtins/methods/kernels.rs", "the_built_in_methods_are_the_same_whatever_kernels_are_added")

*Not here:* the text of a chain is the crate `polaroid_chain`'s (@chain), and the window shows what
Polars says of a method and lets a person pick a call (@gui).

#note(kind: "Polars 0.55.2")[
  An upgrade of Polars goes through the table in steps. A method renamed or with other arguments
  makes its row fail to compile: the row's call is changed to the new one, and the derivation
  checks the rest. A kind added fails the coverage test with "no method reads it, and it is not
  listed": a row is added that calls the Rust method that makes it, or the kind is listed with its
  reason. A kind removed fails to compile, or the test says the schema has no such kind. Other
  fields of a payload make the table panic with each row that no longer fits, and a changed
  serde of a node fails the round trip. A default changed in Rust fails the tests of Python's
  defaults where it touches them.
]

== Notes

`note` is polaroid's own block and no call to Polars: *a text in Typst for whoever reads the
pipeline, with no inputs and no outputs.* The core carries its text and never compiles it; an
editor draws it. A note is a block, and not a part of a node's `ui`, since a group has no `ui`
and a note inside a group needs a place; and every program that checks a file with notes, the
command line too, then knows the name `note`.

#snip("../polaroid_builtins/src/blocks/note.rs", item("Note"))

- *A note checks sound with no inputs and no frames, and a file with a note is written back as it
  was:* `{"typst": "= Wheel bearings\nThe *order* $k = f / f_r$.", "width": 320}` is a whole
  note, and `{}` a note with no text, 400 points wide.
  #example("builtins/blocks/note.rs", "a_note_checks_sound_with_no_inputs_and_no_frames_and_is_written_back_as_it_was", "a_note_with_nothing_given_has_an_empty_text_and_a_width_of_400")
- *A note takes any text, since the core does not compile Typst,* also text that is not Typst.
  #example("builtins/blocks/note.rs", "a_note_takes_any_text_since_the_core_does_not_compile_typst")
- *A width out of 160 to 960 points is refused at `/width`, and both ends are taken.* The core
  judges no range of a schema, so `valid` refuses it: an editor would draw a note of no width,
  or one wider than any screen, and not the note the pipeline file says.
  #example("builtins/blocks/note.rs", "a_note_refuses_a_width_out_of_160_to_960_at_width_and_takes_both_ends")
- *A note writes nothing and has no frame:* `writes` names no note, and the columns of its frame
  are a fault, "`note` gives no output 'frame'".
  #example("builtins/blocks/note.rs", "a_pipeline_with_a_note_has_no_writer_and_no_frame_of_it")
- *A note inside a group is a node of the group like any other.*
  #example("builtins/blocks/note.rs", "a_note_inside_a_group_is_a_node_of_the_group_like_any_other")
- *A note is always enabled:* it has no input to hand on, so `"enabled": false` is a fault at
  stage `Args`, as on every node with no input (@core).
  #example("builtins/blocks/note.rs", "a_note_must_be_enabled_since_it_has_no_input_to_hand_on")

== Polars' options, filled from Python's defaults

Polars' options types have no defaults of their own in their JSON: read plainly, a file would
have to write the five fields of `JoinArgs` that are not optional to say that a join is a left
join. So a built-in block puts `Filled<T>` in its args where Polars' options type `T` stands.
*`Filled` lays the fields the pipeline file gives over Python's defaults of `T` written as JSON, and
reads `T` from that,* so every field left out is what Python's Polars gives it. It only reads:
the core keeps a node's args as the pipeline file wrote them, so a document saved again still leaves
the same fields out.

*Python's defaults are a trait on Polars' own types.* `python()` returns the options Python's
Polars uses when a call leaves them out: Rust's `Default`, unless the impl says otherwise, as
the ones of `AsOfOptions` and `HiveOptions` do. `variants()` returns the options once for each enum variant inside
them that has defaults of its own: for `JoinArgs`, an as-of join with Python's as-of defaults.
The compiler checks every field an impl names, so a field that Polars renames fails the build.
A new block with an options type of Polars adds the impl of `Python` for that type.

#snip("../polaroid_builtins/src/python.rs", item("Python"), part("impl Python for AsOfOptions"))
#snip("../polaroid_builtins/src/filled.rs", item("Filled"), item("lay"), item("fits"))

- *Nothing given is Python's default, for every options type the built-ins use.*
  #example("builtins/python.rs", "nothing_given_is_pythons_default_for_every_options_type_used")
- *A node may leave out the whole options, and gets Python's defaults:* `Filled`'s `Default` is
  `T::python()`, and every built-in block marks its options `#[serde(default)]`.
  #example("builtins/python.rs", "a_node_may_leave_out_the_whole_options_and_gets_pythons_defaults")
- *A field the pipeline file leaves out is Python's default, and a field it gives reaches the
  value.* `{"how": "Left"}` is `JoinArgs::new(JoinType::Left)`.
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
- *Where the options list Python's default of a variant, a pipeline file gives that variant in
  part:* the default join is `Inner`, and `JoinArgs` lists Python's as-of join, so
  `{"how": {"AsOf": {"strategy": "Forward"}}}` has every other field of Python's `join_asof`, and *a
  variant given over its default replaces only the fields it gives.* *An empty object chooses no
  variant:* `{"how": {}}` is refused, as Polars' JSON refuses it.
  #example("builtins/python.rs", "an_asof_join_given_in_part_is_filled_with_pythons_asof_defaults", "a_variant_given_over_its_default_replaces_only_the_fields_it_gives")
  #example("builtins/filled.rs", "an_empty_object_chooses_no_variant")
- *A key the options do not list is refused at its place, at any depth,* as the core refuses
  every key that the schema of a block's args does not list.
  #example("builtins/filled.rs", "a_key_the_options_do_not_list_is_refused_at_its_place_at_any_depth")
- *A value of the wrong kind is refused with serde's reason, at its place inside the options:*
  "invalid type: string \"yes\", expected a boolean" at `/options/nulls_equal`. The options are read
  in one piece, so `Filled` writes the place inside them before the reason, and the core takes it
  into the pointer. Options of the wrong kind as a whole are refused at `/options`.
  #example("builtins/filled.rs", "a_value_of_the_wrong_kind_is_refused_with_serdes_reason_at_its_place_inside_the_options")
- *The schema is Polars' own with no field required.* The core never reads `required`, only the keys
  a schema lists; the editor reads it. *Each field of the options shows Python's default,* the one
  a node gets, written as a pipeline file writes it: `check_extension` shows `true`, where Polars'
  own schema says `false`.
  #example("builtins/filled.rs", "the_schema_is_polars_own_with_pythons_defaults_and_no_field_required")
- *An object inside the options shows its own defaults too, and requires none of its fields,*
  since a pipeline file may give it in part: its schema is a copy of the shared one of the
  `$defs`, which stays as it is. A variant that is not the default, as `AsOf` of a join, keeps its
  `required`.
  #example("builtins/filled.rs", "an_object_inside_the_options_shows_its_own_defaults_too_and_requires_none_of_its_fields")
- *The schema shows the default a node gets, for every options type the built-ins use:* the
  defaults it shows, read as a node's options, are `python()`.
  #example("builtins/python.rs", "the_schema_shows_the_default_a_node_gets_for_every_options_type_used")
- *`check_extension` of CSV's options is on,* as in Python and in `CsvWriterOptions::default()`,
  where Polars' own JSON takes it as off when it is left out: `Filled` takes the first, and the
  schema shows it.
  #example("builtins/python.rs", "check_extension_of_csv_is_on_as_python_says_and_the_schema_shows_it")

*A character is a text of one ASCII character, as in Python, where Polars keeps a byte:* a CSV's
separator and quote are written `";"` and `"'"`, never `59` and `39`. A tab and the ends of a line,
which no key types, are written as their escapes. An options type names the places of its
characters in `Python::characters`, and `Filled` turns the text at each place into Polars' byte
before it reads Polars' type. A number there is refused, with a text that says to write the
character, and so is `null`, *unless the options type declares the place in `Python::nulls`,* as
the quote of `scan_csv`, which `null` turns off. A test puts `null` at each place in Python's
defaults and tries to read them, for every options type, and fails where Polars and the declared
places disagree. *A place may lie inside a variant,* such as `/comment_prefix/Single` of
`CsvParseOptions`; a file that chooses another variant has nothing there, and nothing is turned.

#snip("../polaroid_builtins/src/python.rs", part("impl Python for CsvWriterOptions", end: "quote_char"))
#snip("../polaroid_builtins/src/python.rs", part("impl Python for CsvParseOptions", end: "quote_char\"]"))
#snip("../polaroid_builtins/src/characters.rs", item("bytes"))

- *A character is read as Polars' byte.*
  #example("builtins/characters.rs", "a_character_is_written_as_a_text_of_one_ascii_character_and_read_as_polars_byte")
- *A tab and the ends of a line are written as their escapes,* `"\\t"`, `"\\n"` and `"\\r"` in the
  file and `\t` in the window, as no key types them into a field. The character itself is read too,
  and a default is shown as its escape. This holds at the places of characters alone: a text, such
  as `line_terminator` of `write_csv` or a comment's `Multi`, is taken as it is written.
  #example("builtins/characters.rs", "a_tab_and_the_ends_of_a_line_are_written_as_their_escapes")
  #example("builtins/blocks/sources/csv.rs", "a_file_with_tabs_between_its_fields_is_read")
- *A number, `null`, or a text that is not exactly one ASCII character and no escape, is refused at
  the options:* a byte above 127 would make a CSV file that is not UTF-8 text. A number is refused
  at every place, inside a variant too.
  #example("builtins/characters.rs", "a_character_written_as_a_number_or_as_any_other_text_is_refused")
  #example("builtins/characters.rs", "a_number_at_a_character_of_scan_csv_is_refused_also_in_a_comments_single")
- *A character where Polars reads `null` may be `null`, and the schema shows a text or `null`
  there.* The places declared as `nulls` are those where Polars reads `null`.
  #example("builtins/characters.rs", "a_character_where_polars_reads_null_may_be_null_and_the_schema_shows_it")
  #example("builtins/characters.rs", "the_declared_nulls_are_where_polars_reads_null_for_every_options_type")
- *The schema shows a text of one ASCII character, or an escape, at each place, with Polars'
  description of the field, and Polars' own schema everywhere else, but for the defaults.* The
  object on the way, `SerializeOptions`, is copied into the block's schema rather than changed
  among the shared `$defs`, and so is each choice of `anyOf` or `oneOf` on the way to a place inside
  a variant, as `CommentPrefix` is. A choice tried and left is not copied, and a type that names
  itself is followed once.
  #example("builtins/characters.rs", "the_schema_shows_a_text_of_one_ascii_character_where_a_character_is_written")
- *Every place an options type names as a character is a text in its schema,* for every options
  type the built-ins use, found as the core finds a place in a schema. The schema cannot refuse a
  place it does not find, so a place misspelt in `characters` is found by this test, as it finds
  the test type `Misspelt`.
  #example("builtins/characters.rs", "every_place_an_options_type_names_as_a_character_is_a_text_in_its_schema", "a_place_below_a_type_that_names_itself_is_looked_for_once_and_not_found")

*A Polars type with no `Default` cannot be `Filled`:* `UnpivotArgsDSL`, `RowIndex` and
`ExplodeOptions` have none, so a block that takes one of them must write its own defaults or ask
for every field. A default with a float that is not a number, or is infinite, would be
written as JSON `null` and refuse every read; none of the types used has one, and the test of
`{}` above would find it.

== Where a block does not follow Python, and why <builtins-python>

*Every default of Polars' options types that this chapter promises is in one table, with the
defaults of `glob`, `explode`, `pivot` and the windows' `closed`, `label`, `start_by` and
`include_boundaries`, beside Rust's own default of that field,* so a Polars upgrade that moves
either one fails the test, and its message says which: "polaroid's \`/asof/allow_eq\` is no longer
Python's true", or "Rust's \`/asof/allow_eq\` is no longer false: decide it again". A row without
two values is refused. The table is also the one place to see where polaroid follows Python against
Rust: there the two values differ. It cannot see a field that Polars adds later, which the changes
of an upgrade have to show. The defaults of a block's own fields, such as `n` of `limit`, `width` of
`note` or the windows' `period` and `offset`, are not in it.

#snip("builtins/upgrade.rs", part("// each field", end: "}\"#"))
#example("builtins/upgrade.rs", "a_row_of_the_table_without_two_values_is_refused")

+ *A column is `{"Column": "a"}`, not `"a"`:* an expression is Polars' JSON, and a bare text where
  an expression is taken is not a column. Following Python's Polars means following its defaults
  and behaviour where py-polars and rust-polars differ, not Python's shorthand in the file.
+ *Polars' options are under `options`:* the args are one Polars type whole, and the core takes
  no flattened schema.
+ *The fields of Polars' options have Polars' names,* and the tables of `join`, of the blocks of
  order and of the blocks of columns and shapes above give Python's names; a pipeline file writes
  Polars' names. *The values of a choice are Polars' too:* `"Left"`, `"ManyToOne"` for `"m:1"`,
  `"LeftRight"` for `"left_right"`, `"First"` for `"first"`; `coalesce` is `"JoinSpecific"`,
  `"CoalesceColumns"` or `"KeepColumns"` for `None`, `True` and `False`; `build_side` `"auto"` is
  `null`.
+ *Python's shortcuts are not taken:* a join's `on`, an as-of join's `by`, one `tolerance` for
  numbers and texts (Polars has `tolerance` and `tolerance_str`), timedeltas, `concat`'s
  `how`, which is the two flags `diagonal` and `to_supertypes`, and the names of a pivot's
  `aggregate_function`, which is an expression. A pivot takes one column in `on`, and no date as a
  value of `on_columns`: a date is a whole number of days.
+ *A block has a fixed number of inputs:* three frames are two `concat` nodes.
+ *Not offered:* a join's `allow_parallel` and `force_parallel`; Polars' own (on, off) are
  Python's defaults. A scan's `n_rows`, `row_index_name`, `include_file_paths`, the
  policies of missing, extra and cast columns, and the cloud options (@builtins-sources).
+ *A check reads no rows:* `scan_csv` reads every column as text unless `schema_overrides` types
  it, as Python's `infer_schema=False`, where Python infers types from 100 rows.
+ *Refusals Python does not have:* a `group_by_dynamic` `period` of zero, which Python takes and
  makes no rows of; an aggregation of a window block named like the index or a bound, of which
  Python's streamed run makes two columns of one name; a join's `slice`, which Polars sets itself and stops on;
  a value of a pivot's `on_columns` of another kind than `on`, which Python compares as Polars
  does, and some pairs with a cast without a word;
  a `limit` in a sort's options, which Polars may or may not apply; `top_k` and `bottom_k` with no
  key, or with selectors that find no column. A CSV column that Polars cannot write is refused at
  the check, where Python fails when it writes, and a gzip level above 9 of a CSV file, on which
  Python crashes. `scan_csv` refuses a type for a column its header lacks, which Polars leaves
  as text, and `try_parse_dates`, which finds no date in columns read as text.
+ *Refused earlier than Python refuses them:* an `every` or a `period` below nothing, and an
  `every` of zero or a `rolling` `period` of zero, on which Python stops or panics at the run; a
  length that does not fit the index, which Python finds at the run; an `index_column` that
  Polars cannot type, on which Python panics. One selector in a sort's `by` with an order for
  each of its columns, which Python refuses with an error; `unique` with an empty subset, or with
  selectors that find no column, on which Python stops with an error in memory and a panic when
  streamed; `unpivot` with one name for the column of names and the column of values, which
  Python 1.44 refuses with an error and Python 1.43 with an error unless `on` is empty.
+ *A float of a pivot's `on_columns` over 32-bit floats is read in that width,* where Python
  compares it as a 64-bit float and misses the rows of `0.1`.
+ *Errors Python does not give:* a window block without keys over an index that goes down stops
  the run, where Python's streaming engine gives wrong rows without a word; an as-of join with
  groups over keys that go down stops it, where Python warns and gives wrong rows in both engines
  (@builtins-windows).
+ *Lists stay lists:* `descending` and `nulls_last` are lists in Polars' JSON, so a pipeline file
  writes `[true]` where Python takes `True`.
+ *A compression is Polars' variant with its level inside:* `{"Gzip": {"level": 6}}` for
  `compression="gzip", compression_level=6`; Parquet's `statistics` is Polars' object of flags,
  not `True` or `"full"`; Python's `metadata` is `key_value_metadata`.
+ *The runner owns the output directory:* it makes the directories of a sink's path, where
  Python's `mkdir=False` refuses a directory that is not there, and a sink always keeps the order
  of the rows.
+ *Python 2 changed a default that polaroid keeps as Python 1.43 and 1.44 have it,* until Polars
  is upgraded to the engine of Python 2: `concat_horizontal` pads the shorter frame with nulls,
  which Python 1.43 and 1.44 warn is deprecated, where Python 2 asks for frames of one height,
  and `explode` makes a null row of an empty list, where Python 2 drops it.
