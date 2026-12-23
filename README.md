# polaroid

polaroid is a program that edits and runs data pipelines built on [Polars](https://pola.rs).

- **A pipeline** is one JSON file with a list of nodes or expressions. A node is one operation on a dataframe, and its input is the output of another node. The built-in operations are plain Polars, such as reading a Parquet file, filtering, joining, grouping or writing a CSV file, and we offer one that draws plots using our homemade plotting library zink. Expressions are pure Polars expressions and simply reflect Polars internal JSON representation. Plugins add more operations and functions to call inside Polars expressions and can be loaded at runtime.
- **`polaroid_core`** is the library that reads a pipeline file and turns it into Polars lazy plans. It only converts pipelines into Polars plans: it reads no rows and runs nothing. A run collects all plans in one call, so Polars computes the steps they share once.
- **`polaroid`** is the program built on it. `polaroid check` prints what is wrong in a file and the columns of every output, `polaroid run` executes the plans and writes the output files, and `polaroid gui` opens the file in a window to edit it.

AI was used heavily throughout this project. The level of human review and vetting increases towards the core. While the plotting library Zink is well tested and benchmarked, the code was never reviewed by a human. On the other side, `polaroid_core` was carefully and meticulously vetted by me personally. Over time, the goal is to bring the entire codebase up to the same standard as the core.

Everything below is for release `0.2.0`, which is for Polars `0.55.2`. The full reference is `polaroid-handbook.pdf`, in every archive and on the release page.

## Install: the visual editor

1. Download the archive for your system from the [releases page](https://github.com/dashdeckers/polaroid/releases) and unpack it anywhere. `aarch64` is for 64-bit ARM processors, such as Apple silicon, and `x86_64` for 64-bit Intel and AMD. For Linux and Windows `x86_64` comes in two builds: `compatibility` runs on every such processor, and `performance` is faster but needs AVX2, which most Intel Core processors have had since 2013 and AMD Ryzen from the start. If you do not know, take `compatibility`. Keep the `plugins` directory beside the program.
2. On macOS the program is not signed: run `xattr -dr com.apple.quarantine .` once in the unpacked directory.
3. Open the demo: `polaroid gui demo/fan_hall.json`. It is a pipeline that is also a tutorial: it reads no data file, and its notes lead through the editor step by step. For a pipeline of your own, `polaroid gui plant.json` opens that file, or a new one if it is not there yet. `polaroid` alone, or a double click on the program on Windows, opens the window on a new file; **Load** in the window opens another.

The program runs on Linux with glibc 2.17 or newer (RHEL 7 and newer, but not Alpine or NixOS), on Windows 10 or newer and on macOS 11 or newer.

The window needs a desktop session, and on Linux the library `libxkbcommon`; a Wayland desktop also needs `libwayland-client`, and an X11 desktop `libX11-xcb`, `libxkbcommon-x11`, `libXcursor` and `libXi`. On Windows it draws with DirectX 12, and on Linux with the Vulkan driver of the graphics card, or without the card if there is no such driver or if it fails. If the window does not open, set the variable `ICED_BACKEND` to `vello-cpu`: it then draws without the graphics card. Press **Run** in the window to execute the file; the cards then show rows and pictures.

## Install: a worker that only runs pipelines

It is the same archive and the same program: there is no separate headless build. `check` and `run` open no window and need no display, and on Linux the program needs no library beyond glibc.

```sh
polaroid check plant.json   # faults and the columns of every frame, as one line of JSON
polaroid run plant.json     # writes every target into the file's output directory
```

- **Exit status:** 0 done, 1 the file has faults, 2 wrong arguments, 3 the command failed.
- **Output:** standard output has JSON only (for scripts); standard error has the messages for a person to read.
- **User directory:** `~/.polaroid`, or the directory `POLAROID_USER_DIRECTORY` names. `check` and `run` end with 3 when there is neither a home directory nor that variable.
- **Relative paths** in a file start at the file's own directory, wherever the program is started.
- **One run at a time** per output directory; a second is refused while the first runs.
- `run --verbose` adds Polars' optimized plans to the log; `run --locate` finds the node that failed when Polars does not say.

To build from source instead: Rust 1.97 or newer, then `cargo build --release --locked --workspace`. Always build the whole workspace: a build of one crate alone can compile Polars a second time. The release link needs about 14 GB of memory, and on ARM more than twice as much unless `RUSTFLAGS` is `-C llvm-args=-enable-machine-outliner=never`. Put `libpolaroid_utils.so` (`.dll`, `.dylib`) and `polaroid_utils/groups` into `plugins/utils/` beside the program.

## What a run writes

A run writes only into the pipeline's output directory. The field `directory` names it, as a path relative to the pipeline file, and it is `out` when the field is missing.

```
plant.json
out/
  rows.csv            write_csv: one file
  rows.parquet        write_parquet: one file
  pictures/           write_files: one file for each row, named by an expression
    north.png
  .polaroid_run/
    lock              held while a run is going
    log               what the last run did, with timings
```

- A run first writes every file into `.polaroid_run/new` and moves them into place only when the whole run has succeeded, so a failed run leaves the directory as it was.
- A later run replaces the files it writes and leaves every other file alone.
- A directory that already has other files is refused until a person hands it over with `polaroid hand-over plant.json`. The home directory, a file-system root and the file's own directory are never an output directory.

## What the history keeps

The last button of the editor's bar shows the history of the file: the checkpoints that you set and can go back to, with their branches and labels. It lies beside the pipeline file:

```
plant.json
plant.json.history/
  history.zip         the list of the checkpoints, and the pipeline of each
  lock                empty
  .gitignore          keeps the directory out of a git repository
```

- `history.zip` is an ordinary archive of pipeline files, so any program that unpacks one gets at them.
- When you move or rename a pipeline file, move or rename its directory with it.
- `check` and `run` never look at it.
- A history that polaroid cannot read stays as it is, and no checkpoint is set. Move `history.zip` away to begin a new one.

## Plugins

A plugin adds **kernels** (functions over columns, written in Rust) and **groups** (reusable pieces of pipeline, written as JSON). It is a directory named after the plugin:

```
plugins/utils/
  libpolaroid_utils.so    one library (.so, .dll or .dylib); may be left out
  groups/
    sample.json           one group per file, used as the block `utils.sample`
```

**Install** it in one of three places, searched in this order:

| Place | Loads |
|---|---|
| `plugins/` beside the pipeline file | only after `polaroid allow plant.json utils`, or `--allow utils` for one command |
| `~/.polaroid/plugins/` | by itself |
| `plugins/` beside the program | by itself (the shipped `utils` is here) |

`polaroid plugins plant.json` lists the plugins found, which of them loaded, and why the others did not. Groups need no permission, since a group can do nothing the pipeline file itself cannot.

**Create** one as a Rust crate built as a `cdylib`, depending on `polaroid_plugin = "0.2.0"` from crates.io and on `polars = "=0.55.2"`. Each kernel is a struct (its fields are the keyword arguments) that implements the trait `Kernel`: `field` gives the output type when a query is planned, `call` gives the output column when it runs. The crate `polaroid_utils` is the example to copy.

**Under the hood** a kernel library is an ordinary Polars expression plugin; py-polars can load the same file with `register_plugin_function`.

- Finding a plugin only reads the library's export table and runs none of its code.
- Every library exports a kernel `describe`, which returns its name, its Polars version, and each kernel with the JSON schema of its keyword arguments. polaroid checks calls and builds the editor's forms from that.
- A library built with another Polars, or built to abort on a panic, is refused.
- A kernel's panic is caught and becomes a fault of its node; its result is compared with the type it promised.
- A library beside a pipeline file is remembered by its real path and the hash of its bytes, so a changed library must be allowed again.

## Concepts

| Word | Meaning |
|---|---|
| **Pipeline file** | One JSON document: `polars`, `nodes`, and optionally `directory`, `keep`, `expressions`, `values`, `groups`, `ui`. |
| **Node** | One step: an `id`, a `block`, its `inputs` and its `args`. |
| **Block** | What a node does: `scan_parquet`, `filter`, `join`, `group_by`, `plot`, `write_csv`, ... |
| **Frame** | One output of a node, written `node/output`, such as `trips/frame`. An input names a frame, or is `null` while not wired. |
| **Expression** | A Polars expression, stored as Polars' own JSON. |
| **Named expression** | An entry of `expressions`, used as `{"$expr": "is_long"}`. |
| **Value** | Plain JSON under a name in `values`, used as `{"$value": "top"}`. |
| **Hole** | A place left open, written `{"$arg": "x"}`. |
| **Function** | A named expression with holes. A reference calls it and fills them: `{"$expr": "gross_of", "with": {"x": ...}}`. |
| **Group** | A list of nodes under a name, used as one block. Its holes are filled by the `with` of the node that uses it, or by the group's `defaults`. |
| **Kernel** | A function of a plugin, called as `{"$kernel": "utils.apply_fft", "inputs": [...], "kwargs": {...}}`. |
| **Kept frame** | A frame named in `keep`: computed once, whole, in memory; everything that reads it starts from those rows. |
| **Enabled** | A node with `"enabled": false` hands its first input on unchanged. |
| **Fault** | What `check` finds wrong, with its node and place. Any fault refuses a run. |
| **Incomplete** | A node not wired yet. It is no fault; a run goes on without it. |

## Crates: what a worker uses

| Crate | Does | Main dependencies |
|---|---|---|
| `polaroid` | the program: reads arguments, prints, logs | `polars`, `serde_json` |
| `polaroid_core` | the file, names, `check`, Polars plans; never runs | `polars`, `polars-plan`, `polars-lazy`, `serde`, `schemars`, `indexmap`, `glob` |
| `polaroid_run` | runs a checked pipeline; the only code that writes or deletes output | `polars`, `glob` |
| `polaroid_builtins` | the built-in blocks and expression methods | `polars`, `polars-async`, `calamine` (Excel), `file-format`, `sanitize-filename` |
| `polaroid_trust` | the user directory, plugins directories, allowed libraries | `blake3`, `serde_json` |
| `polaroid_library` | finds, loads and calls plugins | `polars-plan`, `object`, `serde-pickle` |
| `polaroid_plugin` | the helper every kernel library is built on | `polars-ffi`, `polars-arrow`, `schemars`, `serde-pickle` |
| `polaroid_utils` | the shipped plugin: kernels over list columns | `polars`, `realfft`, `butterworth`, `interp` |
| `polaroid_plot` | the block `plot`; draws through Zink (below) | `polars`, `zink_spec` |

The program also links the editor's crates, which a worker never starts.

## Crates: all of them

**Editor**

| Crate | Does | Main dependencies |
|---|---|---|
| `polaroid_gui` | the window, its cards, the program's `gui` command | `iced`, `image`, `rfd`, `jiff`, `sapling-renderdag` |
| `polaroid_iced` | theme and widgets; knows iced and nothing of pipelines | `iced` |
| `polaroid_work` | the worker process behind a window: the program started a second time | `polars`, `serde` |
| `polaroid_session` | keeps the rows of kept frames between edits | `polars` |
| `polaroid_edit` | every edit the window makes to a pipeline file, applied whole or not at all | `serde`, `indexmap` |
| `polaroid_form` | a form made from a JSON schema and a value | `serde` |
| `polaroid_chain` | an expression read as a chain of calls | `serde_json` |
| `polaroid_history` | the checkpoints of a pipeline file, in a directory beside it | `zip`, `serde_json` |

`iced` is pinned to a git revision, not a crates.io release.

**Zink, the drawing crates.** `polaroid_plot` draws plots with them, `polaroid_gui` sets the text of a note with `zink_text` and `zink_svg`, and `polaroid_iced` takes its fonts from `zink_fonts`.

| Crate | Does | Main dependencies |
|---|---|---|
| `zink_spec` | the plot spec: figures drawn from the rows of a Polars frame | `polars`, `schemars`, `strum` |
| `zink_figure` | panels, marks, axes, legends, layout | `kurbo`, `peniko`, `ttf-parser` |
| `zink_list` | the drawing list every backend renders | `kurbo`, `peniko`, `ttf-parser` |
| `zink_text` | text and math, laid out by Typst | `typst`, `typst-layout` |
| `zink_d3` | d3's scales, ticks, shapes, formats, time, colour | `jiff` |
| `zink_palette` | d3's colour schemes | |
| `zink_series` | recordings of samples over a clock | `jiff` |
| `zink_fonts` | the bundled fonts (DejaVu, New Computer Modern Math) | |
| `zink_raster` | PNG output | `vello_cpu`, `png` |
| `zink_svg` | SVG output | `kurbo`, `png` |
| `zink_pdf` | PDF output | `krilla` |
| `zink_iced` | the plot widget for iced | `iced_core`, `iced_widget` |

The tests and both handbooks are in `docs_polaroid/` and `docs_zink/`. Run the tests with `cargo test --workspace` at the top of the repository.

## Licence

MIT or Apache-2.0, at your option. `zink_d3`, `zink_palette` and `zink_figure` also carry code ported from other projects under ISC and BSD-3-Clause, and `zink_fonts` bundles fonts under their own licences. Each of those crates has the notices.
