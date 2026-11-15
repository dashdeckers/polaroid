// The chapter of trust: the user directory, the plugins directories, and the libraries allowed.
#import "figures.typ": *

= Trust <trust>

A plugin is native code, and its kernels run at every check of a file that calls them. The crate
`polaroid_trust` decides which plugins load by themselves and which wait for a person: it knows
the user directory, the plugins directories of a pipeline file in their order, and the libraries
a person allowed. It uses neither Polars nor the core, so the command line and later the editor
share its rules, and its tests build in seconds. It reads no environment: the caller reads the
variable, the home directory and the program's directory, and hands them in, so no test sets a
variable of its own process or touches the real home directory.

One word for each thing:

- the *user directory* is `~/.polaroid`, or the directory the variable `POLAROID_USER_DIRECTORY`
  names;
- a *permission* is a library a person allowed, kept in `allowed.json` in the user directory.

#snip("../polaroid_trust/src/lib.rs", part("pub use"))

== The user directory

#snip("../polaroid_trust/src/user.rs", item("new", body: false))

- *The user directory is the directory the variable names, else `.polaroid` in the home
  directory, else there is none:* "there is no home directory: set POLAROID_USER_DIRECTORY". The
  variable names the user directory itself, not a home to put `.polaroid` in. A relative path is
  made absolute at once, against the working directory, and an empty one is refused. It is
  `~/.polaroid` on every system; Windows' `AppData` is not used.
  #example("trust/user.rs", "the_user_directory_is_the_named_directory_else_dot_polaroid_in_the_home_directory_else_none")

== The plugins directories

- *The plugins directories are `plugins` beside the pipeline file, then the user directory's,
  then the program's,* the directory of the executable, where `utils` ships. They are handed to
  `find` in that order, so the first to have a name wins it (@library). Without a pipeline file
  there are the last two. A pipeline file given by its bare name has the empty directory, and
  its `plugins` is found in the working directory.
  #example("trust/user.rs", "the_plugins_directories_are_beside_the_pipeline_file_then_the_users_then_the_programs")
- *A plugin in the user's or the program's plugins directory loads by itself:* putting it there
  is the act that allows it. A plugin beside a pipeline file is only found until a person allows
  it, since a file someone sent may bring any library. Directories are compared by their absolute
  texts, as `find` makes them, so another spelling of the user's, such as `x/../plugins`, is not
  the user's, and its plugin asks: a mismatch fails safe.
  #example("trust/user.rs", "a_plugin_loads_by_itself_only_from_the_users_or_the_programs_plugins_directory")

== The permissions

`allowed.json` has one JSON object, with a key for each library: its real path, the canonical
form with every link resolved, and its size in bytes and its modification time in nanoseconds
since 1970 when it was allowed.

```json
{
  "/data/plant/plugins/tools/libtools.so": {
    "size": 41234567,
    "modified": 1765195200123456789
  }
}
```

#snip(
  "../polaroid_trust/src/allowed.rs",
  item("allows", body: false),
  item("allow", body: false),
  item("save", body: false),
)

- *A library is allowed by its real path, its size and its time,* and a permission saved is kept
  for the next read. Another size or another time asks again, as after a rebuild or a copy over
  it; a library renamed, or copied elsewhere, asks again, as its real path is another.
  #example("trust/allowed.rs", "a_library_allowed_and_saved_is_allowed_by_the_next_read", "a_library_with_another_size_or_time_asks_again")
  #example("trust/allowed.rs", "a_library_renamed_or_copied_elsewhere_asks_again")
- *A link is allowed by the real path it leads to.* Allowing through a link remembers the file
  it leads to, so another link to that file is allowed too, since it runs the same bytes; a link
  turned to another file asks again.
  #example("trust/allowed.rs", "a_link_is_allowed_by_the_real_path_it_leads_to")
- *A deleted library and a directory are not allowed, and cannot be allowed,* with the system's
  reason or "it is not a file". Nor can a library with a time before 1970, which a count of
  nanoseconds since 1970 cannot keep.
  #example("trust/allowed.rs", "a_deleted_library_or_a_directory_is_not_allowed_and_cannot_be_allowed", "a_library_with_a_time_before_1970_cannot_be_allowed")
- *A missing `allowed.json` allows nothing, and one that does not read is an error that names
  the file,* never an empty set of permissions. A field it does not know is refused too, since a
  save would lose it. An `Allowed` exists only after a read that succeeded, so a damaged file is
  never saved over, and no plugin beside a pipeline is allowed until a person fixes or deletes it.
  #example("trust/allowed.rs", "a_missing_file_allows_nothing_and_a_damaged_one_is_an_error")
- *A save writes the whole object into `allowed.json.new` and renames it over `allowed.json`,* so
  a crash never leaves half a file. It makes the user directory if it is missing and replaces an
  `allowed.json.new` an earlier crash left; a directory it cannot write is an error that names
  the file.
  #example("trust/allowed.rs", "save_replaces_the_file_whole_and_leaves_no_new_file_behind", "save_makes_the_user_directory_and_a_directory_it_cannot_write_is_an_error")

It does not hold against these, each said once here:

- *Other bytes of the same size and time are allowed,* as a hash of the library is not decided.
- *Two saves at the same moment:* the later rename wins, and the other's permission is lost, so
  its plugin asks again.
- *Nothing is synced to the disk before the rename,* so a loss of power can leave `allowed.json`
  empty, which then does not read: every plugin beside a pipeline asks, and none is allowed in
  silence.
- *A library replaced between `allows` and its load* is loaded, since the two are two steps.
