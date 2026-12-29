// The chapter of trust: the user directory, the plugins directories, and the libraries allowed.
#import "figures.typ": *

= Trust <trust>

A plugin is native code, and its kernels run at every check of a file that calls them. The crate
`polaroid_trust` has the rules by which polaroid decides which plugins load by themselves and
which wait for a person: it knows the user directory, the plugins directories of a pipeline file
in their order, and the libraries a person allowed. `polaroid_library`'s `plugins` applies them,
for the command line and the editor alike (@library-plugins). The crate uses neither Polars nor
the core, so the command line and the editor share its rules, and its tests build in
seconds. It reads nothing of the process: the
caller reads the variable, the home directory and the program's directory, and hands them in, so no
test sets a variable of its own process or touches the real home directory.

One word for each thing:

- the *user directory* is `~/.polaroid`, or the directory the variable `POLAROID_USER_DIRECTORY`
  names;
- a *permission* is a library a person allowed, remembered in `allowed.json` in the user
  directory.

#snip("../polaroid_trust/src/lib.rs", part("pub use"))

== The user directory

#snip("../polaroid_trust/src/user.rs", item("new", body: false))

- *The user directory is the directory the variable names, else `.polaroid` in the home
  directory, else there is none:* "there is no home directory: set POLAROID_USER_DIRECTORY". The
  variable names the user directory itself, not a home to put `.polaroid` in. It is `~/.polaroid`
  on every system; Windows' `AppData` is not used. The variable is taken as the system gives it,
  so it cannot be mistaken for the home directory.
  #example("trust/user.rs", "the_user_directory_is_the_named_directory_else_dot_polaroid_in_the_home_directory_else_none")
- *A user directory that is not an absolute path is refused,* one rule for an empty or relative
  variable and an empty or relative home: "`~/.pol` cannot be the user directory: it is not an
  absolute path". A relative one would follow the working directory, so a directory someone sent
  with its own `.polaroid` would bring plugins that load by themselves.
  #example("trust/user.rs", "a_user_directory_that_is_not_an_absolute_path_is_refused")

== The plugins directories

- *The plugins directories are `plugins` beside the pipeline file, then the user directory's,
  then the program's,* the directory of the executable, where a release ships `utils`. They are
  handed to
  `find` in that order, so the first to have a name wins it (@library). Without a pipeline file
  there are the last two. A pipeline file given by its bare name has the empty directory, and
  its `plugins` is found in the working directory.
  #example("trust/user.rs", "the_plugins_directories_are_beside_the_pipeline_file_then_the_users_then_the_programs")
- *So a plugin beside the pipeline file takes its name first, allowed or not.* A file someone sent
  with its own `plugins/utils` hides the person's `utils`, which is then refused as "is not used:
  the name `utils` is taken by …", and the calls of `utils` fail until that one is allowed. A
  person who allows it allows the sender's library under a familiar name.
- *A plugin in the user's or the program's plugins directory loads by itself:* putting it there
  is the act that allows it. A plugin beside a pipeline file is only found until a person allows
  it, since a file someone sent may bring any library. Directories are compared as paths, part
  by part, on every system: another spelling of the user's, such as `x/../plugins`, or a relative
  one, is not the user's, and its plugin asks, so a mismatch fails safe.
  #example("trust/user.rs", "a_plugin_loads_by_itself_only_from_the_users_or_the_programs_plugins_directory")
- *Those two directories are guarded only by who can write in them.* Anyone who can write into
  the user directory or beside the program can put a plugin there that loads by itself, and a
  link in them is trusted wherever it leads. The crate checks no access rights of a directory: a
  program unpacked into a shared directory, or a user directory others can write, trusts them.
- *Running a program from a directory someone sent trusts that directory's `plugins`,* as running
  their program would.
- *Only libraries wait for a person; the groups of a plugin do not,* beside the pipeline file too.
  A group is JSON, as the pipeline file beside it is, and no more trusted than it: it can do
  nothing the pipeline file cannot do, and it calls only kernels that loaded. So a directory
  someone sent can replace one of the person's groups of the same name when that pipeline file is
  checked or run (@cli-plugins).

== The permissions

`allowed.json` has one JSON object, with an entry for each library: the key is its real path, the
canonical form with every link resolved, and the value is the BLAKE3 hash of its bytes when it
was allowed.

```json
{
  "/data/plant/plugins/tools/libtools.so": "9b2c…e41f"
}
```

#snip(
  "../polaroid_trust/src/user.rs",
  item("allowed", body: false),
  item("allow", body: false),
)
#snip("../polaroid_trust/src/allowed.rs", item("allows", body: false))

- *A library is allowed by its real path and the hash of its bytes,* read in a stream, never
  whole into memory; hashing the 84 MB debug library of `utils` takes about 20 ms here, read from
  the page cache. Other bytes ask again whatever their size and time, so an archive extracted over
  an allowed library, with its times restored, asks; the same bytes with another time do not.
  #example("trust/allowed.rs", "a_library_allowed_is_allowed_by_the_next_read", "other_bytes_of_the_same_size_and_time_ask_again")
- *A library renamed, or copied elsewhere, asks again,* as its real path is another.
  #example("trust/allowed.rs", "a_library_renamed_or_copied_elsewhere_asks_again")
- *A link is allowed by the real path it leads to.* Allowing through a link remembers the file
  it leads to, so another link to that file is allowed too, since it runs the same bytes; a link
  turned to another file asks again. Whether a link should ask is open.
- *Allowing returns the real path it remembered,* so a caller can say which file is allowed.
  #example("trust/allowed.rs", "a_link_is_allowed_by_the_real_path_it_leads_to_which_allowing_returns")
- *A deleted library and a directory are not allowed, and cannot be allowed,* with the system's
  reason or "it is not a file".
  #example("trust/allowed.rs", "a_deleted_library_or_a_directory_is_not_allowed_and_cannot_be_allowed")
- *A missing `allowed.json` allows nothing, and one that does not read is an error that names
  the file,* never an empty set of permissions: a file that is no JSON object of texts, a
  directory, and a link, even one that leads nowhere. Allowing reads the file first, so it never
  writes over one that does not read, and no plugin beside a pipeline file is allowed until a person
  fixes or deletes it.
  #example("trust/allowed.rs", "a_missing_file_allows_nothing_and_a_damaged_one_is_an_error_that_allow_does_not_write_over")
  #example("trust/allowed.rs", "a_link_at_allowed_json_does_not_read_even_when_it_leads_nowhere")

== Allowing

Allowing is one call: it takes the lock of `allowed.lock` in the user directory, reads
`allowed.json`, hashes the library, and saves. `Allowed` is what a read found, and only answers
`allows`.

- *The whole file is written into a new `allowed.json.new` and renamed over `allowed.json`,* so a
  crash never leaves half a file. A `allowed.json.new` that a crash left is removed first, and the
  new one is created new, so nothing is written through a link there; a directory there is an
  error that names it. Allowing makes the user directory if it is missing; one it cannot make or
  write is an error that names that directory or the file.
  #example("trust/save.rs", "allowing_replaces_the_file_whole_and_leaves_no_new_file_behind")
  #example("trust/save.rs", "a_link_or_a_directory_at_the_new_file_is_never_written_through")
  #example("trust/save.rs", "allowing_makes_the_user_directory_and_one_it_cannot_write_is_an_error")
- *A permission saved by another program in the meantime is never lost,* since each allowing
  reads the file under the lock. An `Allowed` read before is not changed by it.
  #example("trust/save.rs", "allowing_keeps_every_permission_saved_since_another_read")
- *While another program allows or forgets, allowing is refused at once and writes nothing:*
  "another program is changing what is allowed in `/home/ann/.polaroid`: try again when it is
  done". It does not wait, so a program that hangs while it holds the lock cannot hang another.
  #example("trust/save.rs", "while_another_program_allows_allowing_is_refused_and_writes_nothing")

== Forgetting

Forgetting takes a library's permission back, and is the editor's, for a plugin a person unloads,
or that polaroid refused after the person allowed it (@gui-plugins). It is one call: it reads
`allowed.json`, and where the library's real path has an entry
it takes the lock of allowing, reads again, takes the entry out and saves as allowing does. It
returns that real path, or none when the library was not allowed, also when another program took
the entry out before the lock was taken, and then it writes nothing.

#snip("../polaroid_trust/src/user.rs", item("forget", body: false))

- *A library forgotten is not allowed by the next read,* so its plugin beside a pipeline file
  waits for a person again.
  #example("trust/forget.rs", "a_library_forgotten_is_not_allowed_by_the_next_read")
- *Forgetting one library keeps the others,* since it reads the file under the lock.
  #example("trust/forget.rs", "forgetting_one_library_keeps_the_others")
- *While another program allows, forgetting is refused at once and writes nothing,* with the
  refusal of allowing.
  #example("trust/forget.rs", "while_another_program_allows_forgetting_is_refused_and_writes_nothing")
- *An `allowed.json` that does not read is left as it is,* and forgetting says why, as allowing
  does.
  #example("trust/forget.rs", "an_allowed_json_that_does_not_read_is_left_as_it_is_and_forgetting_says_so")
- *Forgetting what was never allowed is no fault and writes nothing:* not the user directory, not
  `allowed.lock`, and not `allowed.json`. The lock is taken only for a library that is allowed.
  #example("trust/forget.rs", "forgetting_what_was_never_allowed_is_no_fault_and_writes_nothing")
- *A library that is gone cannot be forgotten,* "\`…/libtools.so\` cannot be forgotten: No such
  file or directory (os error 2)", since its real path is what names its permission; that entry
  allows nothing while the file is gone, allows again if the same bytes come back at that path,
  and a person may delete it from `allowed.json`.
  #example("trust/forget.rs", "a_library_that_is_gone_cannot_be_forgotten_and_its_entry_allows_nothing")

The hash notices any change of a library's bytes. It says nothing of whether the library a person
allowed is safe: a permission covers the bytes the person chose, whatever they do. It does not
protect against these two cases, each said once here:

- *A library replaced between `allows` and its load is loaded,* since Polars loads a library by
  its path. `plugins` asks right before each load, so the window is one plugin's
  (@library-plugins); closing it is open.
- *Nothing is synced to the disk before the rename,* so a loss of power can leave `allowed.json`
  empty, which then does not read: every plugin beside a pipeline file asks, and none is allowed in
  silence.
