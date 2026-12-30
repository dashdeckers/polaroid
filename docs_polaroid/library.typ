// The chapter of the library: finding plugins in directories, loading one, and calling its kernels.
#import "figures.typ": *

= Library <library>

The crate `polaroid_library` is how polaroid meets kernel libraries (@plugin) at run time: it
finds them in the directories a caller names, loads one when asked, builds calls of its kernels,
and hands them to the core as its table of kernels. Polars is the only loader in the process, so
the crate asks Polars to load a library, as any query that calls a plugin would, and has no
`unsafe` at all. Of the core it uses only the reading of group files, the table of kernels it
builds and the registry it adds groups to. `find` takes the directories a caller names, in the
caller's order, and knows nothing of trust; `plugins` names them for a pipeline file and decides
by the rules of `polaroid_trust` which plugins load (@library-plugins).

One word for each thing:

- a *plugins directory* is a directory the caller names, such as `plugins` beside a pipeline file;
- a *plugin directory* is a directory `<name>` inside a plugins directory, with one library in it,
  a directory `groups`, or both;
- a *plugin* is a plugin directory, its library and its groups, found under its name;
- a *group file* is `groups/<group>.json` in a plugin directory; the group it has is a *group of
  the plugin*, and a pipeline file uses it as `<plugin>.<group>` (@core);
- the *description* is what a library says of itself through its kernel `describe`
  (@plugin-describe).

A plugin goes from the disk to a call in five steps, and `plugins` takes each for the command
line and the editor alike (@library-plugins): `User::plugins` names the plugins directories
(@trust); `find` lists them; `may_load` says for each plugin whether it may load; `Plugin::load`
loads it; and `kernels` makes the core's table from what was found and loaded, while
`Registry::plugin` adds the groups of every plugin found, before `check` (@core).

The crate's surface is this, and nothing else:

#snip("../polaroid_library/src/lib.rs", part("pub use"))

== Two stages

Finding and loading are two steps, and the types say which one a plugin has passed: `find`
returns each `Plugin` it found, and only `Plugin::load` gives a `Loaded` plugin, whose kernels can
be called. Each is a `polaroid_library::Kernel`, a loaded kernel's call, not the trait `Kernel`
of @plugin. Nothing loads by itself.

- *Finding runs no code of a plugin.* It lists the plugins directories, applies the rules below,
  and reads each library's export table from its file with the crate `object`, which only reads
  the file. So `polaroid plugins` can list a plugin it found without loading it, as the editor does,
  and a plugin beside a pipeline file that someone sent runs nothing until a person allows it
  (@cli-plugins).
- *Loading runs the library.* It reads the export table again, since the file may have changed
  since it was found, asks Polars to call the library's `describe`, and checks the description:
  its name is the directory's, its Polars version is this build's exactly, it was built to unwind
  on a panic, and each kernel has a kernel name and is exported with both its symbols. Loading
  reads the description, which must be exactly one text, and refuses anything else: a description
  that does not read is most often that of a library built with another `polaroid_plugin`, such
  as one built before the description said whether it unwinds, and the refusal says to build it
  again.

#snip("../polaroid_library/src/plugin.rs", item("Found"), item("Plugin"))
#snip("../polaroid_library/src/find.rs", item("find", body: false))
#snip("../polaroid_library/src/load.rs", item("load", body: false))

- *A plugin in either plugins directory is found,* with its directory.
  #example("library/find.rs", "a_plugin_in_the_first_plugins_directory_is_found")
- *Finding reads the export tables only.* A library of another Polars and a library in a directory
  of the wrong name are both found, since only their descriptions tell, and loading refuses them.
  A text file named like a library is refused with the reason of `object`, not of Polars.
  #example("library/find.rs", "finding_reads_export_tables_only_so_a_library_that_would_not_load_is_found")
- *A found plugin, loaded, has the kernels its library describes,* with their kinds, inputs and
  schemas.
  #example("library/load.rs", "a_found_plugin_loaded_has_the_seven_kernels_of_utils_with_their_kinds")
- *Loading reads the export table again,* so a library replaced after it was found, by one that
  would make Polars panic, is refused before Polars sees it.
  #example("library/load.rs", "loading_reads_the_exports_again_so_a_library_replaced_after_finding_is_refused")

Finding is cheap for real files, but a file crafted to be read can make it take much memory:
`object` caches each symbol name it reads, and finding sets no cap.

Loading runs the library's code on the calling thread, as a query would: a library can hang there,
abort the process, or take memory as it likes. So a caller loads where the session runs, not in
the editor's own thread.

== Plugin directories

- *The first plugins directory to have a name wins it.* A plugin directory of that name in a later
  one is not used, and not even read, and it is reported with the winner's path.
  #example("library/find.rs", "with_one_name_in_both_the_first_wins_and_the_second_is_not_used_nor_read")
- *There is no fallback:* any entry whose name is a plugin name takes it, whatever it is: a plugin
  directory, one that finding refuses, a link to nothing, or a file, which is otherwise passed
  over. If the winner is refused or is no plugin, the name has no plugin, so a pipeline that brings
  its own `utils` never computes with another one in silence. A plugins directory that cannot be
  read, a link to nothing among them, would take names that are not known, so finding ends there:
  no later plugins directory is read, and each call of a plugin it might have had finds none.
  #example("library/taken.rs", "there_is_no_fallback_any_entry_with_a_plugin_name_takes_it_even_one_refused_or_passed_over")
  #example("library/taken.rs", "a_plugins_directory_that_cannot_be_read_such_as_a_link_to_nothing_ends_the_finding")
- *A plugin directory has one library,* the one file whose extension is the platform's: `so` on
  Linux, `dll` on Windows, `dylib` on macOS, in any case, links followed. So one directory can
  carry the builds of every system side by side. Cargo's companions, such as `utils.pdb` or
  `libutils.d`, and a versioned `libutils.so.1` are not libraries; other files, such as a README,
  are passed over.
  #example("library/find.rs", "the_extension_of_a_library_is_compared_without_case")
  #example("library/find.rs", "a_versioned_library_and_the_companions_cargo_writes_are_passed_over")
- *An entry that cannot be read is refused,* such as a link to a build directory that `cargo clean`
  removed, so a plugin does not vanish in silence.
  #example("library/refused.rs", "a_link_to_a_missing_plugin_directory_is_refused_as_one_that_cannot_be_read")
- *A name has lower-case letters, digits and `_`, and starts with a letter,* for a plugin and for a
  kernel. A name is a directory on systems that ignore case and on those that do not, and it is
  written in pipeline files that travel between them.
- *Hidden entries are passed over,* those whose names start with `.`, in a plugins directory and in
  a plugin directory: macOS leaves `._libutils.so` files on shared drives, which would otherwise be
  a second library.
  #example("library/find.rs", "hidden_entries_are_passed_over")
- *A missing plugins directory is nothing,* neither a plugin nor a refusal; a link to nothing in
  its place is not missing, but cannot be read, and no plugins directory after it is read.
  #example("library/taken.rs", "a_plugins_directory_that_cannot_be_read_such_as_a_link_to_nothing_ends_the_finding")
- *Links are followed:* a plugin directory reached through a link is found at the link's path, and
  a library reached through a link is found; both load.
  #example("library/find.rs", "a_plugin_directory_reached_through_a_link_is_found_at_the_link_and_loads", "a_library_reached_through_a_link_is_found_and_loads")
- *A plugins directory named twice is read once,* as when a pipeline file in the user directory
  names the user directory's `plugins` both as its own and as the user's. Two paths are the same
  when their absolute texts are: `find` makes each path absolute, so that a later change of the
  working directory does not change its text, and keeps `..` and links as they are written.
  #example("library/find.rs", "a_plugins_directory_named_twice_is_read_once")
- *The result is the same on every run:* the entries are taken in name order, since a directory
  lists them in any order, and the plugins are given in name order.
  #example("library/find.rs", "the_result_is_the_same_on_every_run_in_name_order")

== Groups

A plugin directory may have a directory `groups` of JSON files, with or without a library. Each
file is one group, named by the file's name without `.json`, and used in a pipeline file as
`<plugin>.<group>`, such as `utils.sample` (@core, "Groups of plugins"). A group file is the
core's `Group` and the version of Polars it is for:

```json
{
  "polars": "0.55.2",
  "defaults": { "keep": { "Column": "ok" } },
  "nodes": [
    { "id": "rows", "block": "input" },
    { "id": "chosen", "block": "filter", "inputs": ["rows/frame"],
      "args": { "predicates": [{ "$arg": "keep" }] } },
    { "id": "frame", "block": "output", "inputs": ["chosen/frame"] }
  ]
}
```

- *Finding reads each group file and runs no code.* A group is JSON that only built-in blocks,
  groups and kernels read, so reading it belongs to finding. Each `Plugin` has its directory, its
  library if it has one, and its groups. *A plugin of groups alone is a plugin with no library:*
  `library` is none, and `load` gives it with no kernels and runs nothing.
  #example("library/groups.rs", "a_plugin_directory_may_have_groups_and_no_library_and_is_then_a_plugin_with_no_library")
- *The groups are read under their file names, in name order,* the extension exactly `json`, so
  a group is read from `groups/<group>.json` in the plugin directory, and `keep.JSON` is passed
  over: one name never has two files.
  #example("library/groups.rs", "each_group_file_is_read_under_its_name_in_name_order_beside_a_library")
- *Finding takes only regular files, links followed, and reads each group file as a pipeline file
  is read,* with the core's `read`, so its JSON is read up to its first mistake before its text
  is stored, a key twice is refused as it is in a pipeline file, and the version of Polars must be
  this build's exactly, since Polars' JSON of one version can read differently under another without
  an error. Finding runs on every command, also over the plugins directory beside a pipeline file
  someone sent, so a link named `large.json` to a large file that is not JSON is refused at its
  first byte.
  #snip("../polaroid_core/src/document/file.rs", item("read", body: false))
  #example("library/groups.rs", "a_group_file_that_links_to_a_megabyte_that_is_not_json_is_refused_at_its_first_byte")
- *A group file that does not read, is for another Polars, or has a name against the rule is
  refused alone,* and the plugin and its other groups are still found. Everything about a group's
  meaning, such as a block that does not exist or a hole of two kinds, needs the registry, and is a
  fault at each use when the core checks a pipeline file.
  #example("library/groups.rs", "a_group_file_that_does_not_read_is_refused_alone_and_the_rest_is_kept")
- *Other files, hidden entries and directories in `groups` are passed over.* A plugin directory
  that finding refuses whole, for a library that is no library, say, is refused with its groups,
  since a plugin directory is one unit.
  #example("library/groups.rs", "files_in_groups_that_are_no_json_hidden_ones_and_directories_are_passed_over")
- *The first plugins directory to have a name wins its groups too:* nothing is merged, and the
  groups of the second are not read.
  #example("library/groups.rs", "with_one_name_in_both_plugins_directories_the_groups_of_the_second_are_not_read")
- *A caller hands every plugin found to the registry,* with its groups, so that a missing plugin
  and a missing group read apart in a fault:
  ```rust
  for plugin in &found.plugins {
      registry.plugin(plugin.name(), plugin.groups().to_vec());
  }
  ```
  #example("library/pipeline/groups.rs", "a_group_found_beside_a_library_or_alone_is_used_in_a_pipeline_file_by_its_name")
- *A group file that calls a library by its path is found, and each use of it is refused* by the
  core, before Polars sees the call, so a group file can run no code, as a pipeline file cannot.
  #example("library/pipeline/groups.rs", "a_group_file_that_calls_a_library_by_its_path_is_found_and_each_use_of_it_is_refused")
- *A refused group file leaves its use without a group,* "the plugin `kit` has no group
  `broken`". A call of a kernel of a plugin with no library reads "the plugin \`kit\` has no
  library in \`…/plugins/kit\`", whatever the refusals after it.
  #example("library/pipeline/groups.rs", "a_group_file_refused_leaves_its_use_without_a_group_and_its_plugin_without_a_library")

== Refusals

An entry that is not used is a `Refused`: its path, a reason whose subject is that path, and the
plugin it would be, if its name is a plugin name. One
refusal never stops the others, and each refusal test also checks that a `utils` beside it is
still found and loads.

#{
  set par(justify: false)
  set text(size: 8.5pt)
  table(
    columns: (1.1fr, auto, 2fr),
    stroke: (x, y) => if y == 0 { (bottom: 0.6pt + faint) } else { (bottom: 0.3pt + faint.lighten(60%)) },
    inset: (x: 4pt, y: 4pt),
    table.header([*what*], [*stage*], [*the reason*]),
    [a plugins directory or an entry in one that cannot be read: it is no directory, a link to nothing, a link loop, no access rights; no plugins directory after such a one is read], [finding],
      [`cannot be read: Not a directory (os error 20)`, the system's text],
    [a library directly in a plugins directory], [finding],
      [`is not in a plugin directory: a library goes in a directory named after its plugin`],
    [a directory whose name is no plugin name], [finding],
      [#raw("`My-Utils` is not a plugin name: it has lower-case letters, digits and `_`, and starts with a letter")],
    [a name an earlier plugins directory has], [finding],
      [#raw("is not used: the name `utils` is taken by `/…/plugins/utils`")],
    [no library and no directory `groups`], [finding],
      [#raw("has no library and no groups: a plugin directory has one `.so` file, a directory `groups`, or both")],
    [two libraries or more], [finding], [#raw("has more than one library: `libone.so`, `libtwo.so`")],
    [a library file that cannot be read], [finding], [#raw("`libutils.so` cannot be read:") and the system's text],
    [a file that is not a library], [finding], [#raw("`libtext.so` is not a library: Unknown file magic"), the text of `object`],
    [a library whose export table does not read], [finding], [#raw("`libutils.so` has no export table that reads:") and the text of `object`],
    [a library that is no Polars plugin], [finding],
      [#raw("`libx.so` is not a Polars plugin: it does not export `_polars_plugin_get_version`"), or `get_last_error_message`],
    [a Polars plugin that does not describe itself], [finding],
      [#raw("`libpanicking.so` does not describe itself: it does not export `_polars_plugin_describe`"), or `field_describe`],
    [a library whose path is not UTF-8], [finding], [`has a library whose path is not UTF-8`],
    [a directory `groups` that cannot be read], [finding], [`cannot be read:` and the system's text],
    [a group file that is no JSON, has an unknown field, or has a key twice], [finding],
      [#raw("does not read: line 1, column 41: the key `nodes` is there twice")],
    [a group file for another Polars], [finding], [`is for Polars 0.54.0, and this is Polars 0.55.2`],
    [a group file whose name is no group name], [finding],
      [#raw("`Sample` is not a group name: it has lower-case letters, digits and `_`, and starts with a letter")],
    [Polars fails to load it, or `describe` fails], [loading], [`does not load:` and the first line of Polars' text],
    [Polars panics while it loads it], [loading], [`does not load: Polars panicked while it loaded the library`],
    [a description that is not exactly one text, or no JSON of the right shape], [loading],
      [`does not describe itself in one text`, or #raw("has a description that does not read, as a library built with another `polaroid_plugin` has: build it again with this polaroid's (missing field `unwinds` at line 1 column 7012)"), with the text of `serde_json`],
    [a directory named unlike its description], [loading],
      [#raw("is named `copy`, but its library describes the plugin `utils`")],
    [a library of another Polars], [loading], [`was built with Polars 0.54.0, and polaroid uses Polars 0.55.2`],
    [a library built to abort on a panic], [loading],
      [#raw("was built to abort on a panic, which would end polaroid: build it with `panic = \"unwind\"` in its Cargo profile")],
    [a kernel whose name is no kernel name], [loading],
      [#raw("describes the kernel `Fft`, which is not a kernel name:") and the rule],
    [a kernel described and not exported], [loading],
      [#raw("describes the kernel `zip_binary` and does not export `_polars_plugin_zip_binary`")],
  )
}

- *A text file named like a library is refused by its export table,* before Polars sees it.
  #example("library/refused.rs", "a_text_file_named_like_a_library_is_refused_by_its_export_table")
- *The other refusals of finding a library are pinned on copies of the library of `utils`:* one
  that does not export `_polars_plugin_get_version`, renamed in its bytes as for `zip_binary`
  below; one whose table of symbol names is overwritten, so that no name reads; and one that
  cannot be opened.
  #example("library/refused.rs", "a_library_that_does_not_export_get_version_is_refused_as_no_polars_plugin", "a_library_whose_symbol_names_do_not_read_is_refused_by_its_export_table", "a_library_file_that_cannot_be_read_is_refused")
- *The refusals of loading are pinned the same way:* a copy that needs a library that is not there
  does not load, and Polars 0.55.2 does not say which library, only "dlopen failed"; a copy whose
  description lacks the field `unwinds` does not read; and a copy that describes the kernel
  `Apply_butterworth` is refused by the rule of a kernel's name.
  #example("library/load.rs", "a_library_that_needs_a_missing_library_does_not_load_and_polars_does_not_say_which", "a_library_whose_description_lacks_a_field_is_refused_as_built_with_another_polaroid_plugin", "a_library_that_describes_a_kernel_with_no_kernel_name_is_refused_when_loaded")
- *A library of another Polars is refused when it is loaded,* naming both versions. Only its
  description says which Polars it was built with; the example library `another_polars` says
  0.54.0 through the same boundary a real one would.
  #example("library/load.rs", "a_library_built_with_another_polars_is_refused_when_loaded_naming_both_versions")
- *A library built to abort on a panic is refused when it is loaded,* since a kernel's panic would
  end polaroid where it is otherwise a fault. The refusal says what to change in the plugin. The
  example library `aborting` says so through the same boundary, as `another_polars` does of its
  Polars (@plugin-describe).
  #example("library/load.rs", "a_library_built_to_abort_on_a_panic_is_refused_when_loaded_saying_what_to_change")
- *A library that describes a kernel it does not export is refused when it is loaded,* before
  Polars could look the symbol up. The test copies the library of `utils` with one symbol renamed
  in its bytes, so the copy describes `zip_binary` and does not export its call.
  #example("library/load.rs", "a_library_that_describes_a_kernel_it_does_not_export_is_refused_when_loaded")
- *A library whose description has no rows is refused when it is loaded,* as is any description
  that is not exactly one text. The example library `no_rows` returns a text column of no rows.
  #example("library/load.rs", "a_library_whose_description_has_no_rows_is_refused_when_loaded")
- *A plugin directory that cannot be read, and a library whose path is not UTF-8, are refused when
  found,* the second since Polars loads a library by the text of its path.
  #example("library/refused.rs", "a_plugin_directory_that_cannot_be_read_is_refused")
  #example("library/refused.rs", "a_library_whose_path_is_not_utf8_is_refused")

== Calling a kernel

A kernel of a loaded plugin is addressed by its plugin and its name, `utils.kernel("agg_lists")`,
and `call` returns the Polars expression that calls it on the input expressions with the kwargs
pickled, as py-polars pickles them. `call` checks no kwargs: a kwargs error arrives when the
query is planned or run, in Polars' words, such as `the plugin failed with message: agg_lists:
kwargs refused: list_length: …`. The flags come from the kernel's kind alone (@plugin-flags): a
wrong flag is silently wrong. They are right for Polars 0.55.2, which calls `RETURNS_SCALAR` and
`LENGTH_PRESERVING` mutually exclusive (`polars-plan` `src/plans/options.rs`); py-polars 2.1.0
writes both for `returns_scalar`, and polaroid writes `RETURNS_SCALAR` alone.

#snip("../polaroid_library/src/kernel.rs", item("call", body: false), part("let flags = match kind", end: "};"))

- *Every kernel of a loaded plugin returns what the kernel returns directly,* in both engines, with
  kwargs of every shape the seven take: ranges as pairs and with bounds, both ranges missing,
  integers where floats are meant, and an explicit null.
  #example("library/call.rs", "every_kernel_of_a_loaded_plugin_returns_what_the_kernel_returns_directly_in_both_engines")
- *`agg_lists` of a loaded plugin is an aggregation,* in `group_by().agg` in both engines, as it is
  in process.
  #example("library/call.rs", "agg_lists_of_a_loaded_plugin_is_an_aggregation_in_group_by_in_both_engines")

== Kernels in a pipeline file

A pipeline file calls a kernel with `$kernel` (@core, "Kernels"). `kernels` builds the core's
table from what `find` found and what each load gave, and `plugins` feeds it what it already
has (@library-plugins). Its entries come in the order of precedence, and the core
keeps the first entry of a name: each kernel of a loaded plugin, then each plugin with no library,
then, for each other plugin, why it is not loaded: a reason from loading first, then "is found
and not loaded", then a reason from finding. Reasons from finding come in the order of the
directories.

#snip("../polaroid_library/src/kernels.rs", item("kernels", body: false))

```json
{ "$kernel": "utils.agg_lists", "inputs": [{ "Column": "values" }],
  "kwargs": { "list_length": 4, "aggregation": "mean", "empty": "null", "strict": true } }
```

- *Each kernel of a loaded plugin is named `<plugin>.<kernel>`,* with the inputs and the kwargs
  schema its library describes, `$defs` and all, and its call is `call` above. The file has the call
  as written: the library's path, the pickled kwargs and the flags are made at each check, and never
  saved.
  #example("library/pipeline/calls.rs", "the_table_lists_each_kernel_of_a_loaded_plugin_as_plugin_dot_kernel_with_what_it_takes")
  #example("library/pipeline/calls.rs", "a_pipeline_file_with_a_kernel_call_is_saved_as_written_with_no_path_bytes_or_flags")
- *A call in a pipeline file gives what the kernel gives when called directly,* as an aggregation
  of `group_by`, elementwise in `with_columns`, and as the input of another call.
  #example("library/pipeline/calls.rs", "agg_lists_in_a_group_by_of_a_pipeline_file_gives_what_its_direct_call_gives")
- *Its kwargs and inputs may come from a value, a named expression, a function and a group,* as
  anything in the args may.
  #example("library/pipeline/calls.rs", "kwargs_and_inputs_may_come_from_a_value_a_named_expression_a_function_and_a_group")
- *`null` is taken where the kernel's schema takes it,* as `"min_freq": null` of
  `apply_butterworth` and `"slices_include": null` of `agg_slices`, and gives what the direct call
  gives.
  #example("library/pipeline/calls.rs", "null_is_taken_where_a_kernel_allows_it_and_gives_what_its_direct_call_gives")
- *A plugin that cannot be called says why at each of its calls:* a plugin found and not loaded,
  "`utils.any`: the plugin `utils` is found and not loaded"; a plugin refused when loaded, with the
  reason of the load; and a plugin directory refused when found, with the reason of finding, when
  its name is a plugin name. Of a name in two plugins directories, the first directory's reason
  is given, as it took the name. A kernel that a loaded plugin does not have is "no kernel is
  called 'utils.nope'".
  #example("library/pipeline/refused.rs", "a_plugin_not_loaded_refused_when_loaded_or_refused_when_found_says_why_at_the_call")
- *A plugin of groups alone that took the name says so with its directory,* so a `utils` of groups
  beside a pipeline file someone sent, before the person's installed `utils`, is named where its
  kernel is called: "\`utils.agg_lists\`: the plugin \`utils\` has no library in
  \`/data/plant/plugins/utils\`", and the installed one is "not used: the name \`utils\` is taken by
  …".
  #example("library/pipeline/refused.rs", "a_plugin_of_groups_alone_that_takes_the_name_of_an_installed_one_is_named_at_a_call_of_a_kernel")
- *The core checks the kwargs at their top level, and the kernel reads them at stage `Columns`.*
  A required kwarg left out, a kwarg not described and one of the wrong kind are faults at stage
  `Args`. A whole number where an integer is meant is the kernel's rule, so
  `"list_length": 4.0` reaches the kernel. A value the schema alone does not refuse, such as `"aggregation": "avg"`,
  is refused by the kernel when Polars asks for the columns, at stage `Columns`: "Polars cannot
  tell its columns: the plugin failed with message: agg_lists: kwargs refused: aggregation: …".
  #example("library/pipeline/refused.rs", "a_value_the_schema_alone_does_not_refuse_is_refused_by_the_kernel_at_the_columns_step")

#note(kind: "Polars 0.55.2")[
  Polars keeps each library it loaded for the life of the process, under the text of its path,
  and never unloads one. A library rebuilt at the same path is seen only by the next process, and
  loading a plugin a second time describes the copy already loaded. A loaded library must never be
  overwritten in place, which can end every process that has it loaded: copy the new one beside
  it and rename it over, or install it while polaroid is not running. On Windows a loaded library
  cannot be replaced at all. A plugin refused when it is loaded was loaded by Polars all the same,
  and stays in the process like any other: a new copy at the same path is seen only after a
  restart, whatever the refusal said.

  A symbol that Polars looks up and does not find is a panic in Polars, not an error:
  `_polars_plugin_get_version` when it loads a library, a kernel's two symbols when a call is
  planned or run. So finding and loading read the export table first, and a panic while loading is
  caught, in case the file changed in between. A panic is still printed on the error output, by
  Polars or by the library's own code in `describe`, beside the clean refusal that follows it.

  The tests make their own plugins directories in a new temporary directory each, and copy the
  libraries that cargo built into them at run time. Each copy has a path no other test uses, so
  Polars loads it afresh, and no test depends on what another loaded.
]

== The plugins of a pipeline file <library-plugins>

`plugins` is the one rule by which the plugins of a pipeline file load, and the command line and
the editor both call it. It takes the five steps above with the rules of @trust: it names the
plugins directories of the file, finds them, checks each name to allow, decides each plugin
right before its load, adds every plugin found to the registry with its groups, and makes the
table of kernels. A caller gives the pipeline file, or none for the user's and the program's plugins
alone, the names a person allows for one call, such as the command line's `--allow`, and its
registry; it says what comes back in its own way (@cli-plugins).

#snip("../polaroid_library/src/plugins.rs", item("Plugins"), item("plugins", body: false), item("may_load"))

- *A plugin in the user's or the program's plugins directory loads by itself, and one beside the
  pipeline file only if it is allowed,* remembered in `allowed.json` or named to allow. Else it
  waits for a person, as `waits` says, and its load is a `Refused` whose reason says how to allow
  it, which `kernels` gives at each call of it before "is found and not loaded". A caller tells a
  plugin that waits from one refused by `waits`, never by the reason's words. A plugin of groups
  alone has no library to allow, and loads.
  #example("library/decided.rs", "a_plugin_beside_the_file_loads_only_when_allowed_and_one_in_the_user_directory_by_itself")
- *Each plugin is decided right before its load,* so the window between the hash and the load
  that @trust names is one plugin's and is not closed.
- *A registry only gains plugins:* `Registry::plugin` adds one or replaces it and takes none
  out, so a program that stops using a plugin makes a new registry and calls `plugins` again.
- *A name to allow is a plugin beside the file with a library, or `plugins` is `Unallowable` and
  loads and adds nothing:* a mistake of the person, "no plugin \`tools\` is beside
  \`plant.json\`; found: \`utils\`", the part after `;` only when one is found, or "the plugin
  \`kit\` has no library to allow: its groups are used without one"; else the entry of that name
  beside the file that `find` refused. `beside` gives the command `allow` the same answer.
  #example("library/decided.rs", "allowing_a_name_no_plugin_beside_the_file_has_is_a_mistake_that_names_those_found")
- *An `allowed.json` that does not read allows nothing,* and `unread` says so; `lines` gives that
  line first, then the line of each plugin not loaded and each entry refused, its path and then
  its reason, as a `Refused` writes itself.

The rest of the rule is pinned through the command line, which prints all of it (@cli-plugins).
