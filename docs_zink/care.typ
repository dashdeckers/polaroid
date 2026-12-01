// The chapter of care: what was checked in each crate, what was measured, its licences, and what stayed in rustd3.
#import "../docs_polaroid/figures.typ": *

#show table: set text(size: 8.5pt)
#show table: set par(justify: false)

= How carefully each crate was looked over <zink-care>

Every Zink crate but `zink_spec` came from rustd3 as it was. The move renamed every path,
settled every feature
gate and pointed the tests at `docs_zink`; it rewrote nothing else. The crates differ in how they
were written in rustd3, and that is what this chapter shows, crate by crate.

#note(kind: "Read this first")[
  *Every crate that came from rustd3 was checked the same way, and none was reviewed.* Each is
  formatted with polaroid's
  rustfmt and clean under the shared clippy table, with clippy on all targets giving no warning,
  and its tests pass: 3,674 tests, none failing and one ignored, as in rustd3. The 114 example
  pictures, as SVG and PNG, were the same bytes as rustd3’s. No crate was reviewed against
  polaroid's code standard: it was decided that unit tests inside `src`, long files and doc
  comments of several lines are accepted as they are for the move. The numbers below are measured
  on the moved tree; they say where the code differs from that standard, not whether it is right.
]

== What is measured

Lines are source lines under `src`, after polaroid's rustfmt, without the tests in `docs_zink`.
The next three columns count where the code departs from polaroid's code standard, as the
follow-ups of the move measure it: files over 400 lines, unit tests inside `src`, and lines over
100 characters. The last column says whether the crate's
own documentation, its first `//!` lines, still describes rustd3.

#table(
  columns: (23mm, 15mm, 15mm, 15mm, 15mm, 1fr),
  align: (left, right, right, right, right, left),
  [*Crate*], [*Lines*], [*Files over 400 lines*], [*Unit tests in `src`*], [*Lines over 100*], [*Crate docs that still describe rustd3*],
  [`zink_fonts`], [105], [0], [0], [0], [no; its `LICENSE` still names rustd3-fonts],
  [`zink_d3`], [22,294], [6], [48], [65], [yes: they send applications to the `rustd3` facade, and name a `derive` feature that is gone],
  [`zink_palette`], [2,064], [0], [0], [0], [no],
  [`zink_series`], [2,936], [2], [17], [1], [no],
  [`zink_list`], [2,923], [1], [8], [0], [no],
  [`zink_text`], [1,857], [0], [8], [3], [no],
  [`zink_svg`], [799], [1], [2], [1], [no],
  [`zink_raster`], [1,671], [2], [4], [0], [yes: they name features `raster`, `png` and `tiny-skia`, which the crate does not have],
  [`zink_pdf`], [735], [1], [0], [0], [yes: they call it the feature `pdf`, which is `zink_figure`'s],
  [`zink_figure`], [33,992], [31], [161], [11], [yes: the facade, re-exports of kurbo, peniko and typst that are gone, features `raster` and `tiny-skia`, and `text::Fonts::with` for `zink_text::Fonts::with`],
  [`zink_iced`], [14,897], [8], [103], [5], [yes: "iced integration for rustd3", and the facade; the module `font` too],
  [`zink_testkit`], [1,798], [0], [46], [2], [yes: "every rustd3 crate"],
  [*All*], [*86,071*], [*52*], [*397*], [*88*], [],
)

With the tests, the examples and the test kit, the moved tree holds 188,797 lines of Rust in 587
files. The longest files are in `zink_iced`: `plot/state.rs` has 3,736 lines, `plot/area.rs` 1,449 and
`plot/state/gestures.rs` 1,229. Then comes `zink_figure`'s `theme/settings.rs` with 1,001. The 397
unit tests sit in 106 files; moving them out means making private items visible, or writing the
tests again through the public surface. The lines over 100 characters are all comments and strings,
which rustfmt does not wrap. Beside the crate docs, a few comments still give a test command with
rustd3’s target names.

Every crate root but those of `zink_fonts`, `zink_spec` and `zink_testkit` sets three lints of
its own,
`clippy::must_use_candidate`, `clippy::return_self_not_must_use` and
`missing_debug_implementations`, and `zink_iced`'s also forbids unsafe code. They stay there for the
move, and go into the shared table later if polaroid's crates pass them. `zink_figure`'s manifest
still names `typst`, which its code no longer uses since text moved to `zink_text`.

The workspace's table of lints refuses `unwrap`, and its `clippy.toml` allows it in tests
(`allow-unwrap-in-tests`): Zink's tests unwrap throughout, and a test that panics fails, which is
what a test is for. The setting holds for polaroid's tests too, which do not use it.

== The one crate that was reviewed

`zink_spec` did not come from rustd3, and it is not in the table above, whose sums are of the
moved tree. It was all of polaroid's crate `polaroid_plot` but its block. Before it was cut out it was read against polaroid's code standard, and the 33 places where it
fell short of that were fixed. It has 4,859 lines under `src` in 36 files, the longest of
233 lines; no unit test in `src`; no line over 100 characters; one doc comment of one line on each
unit; and no lint of its own at its root. Its 149 tests are in `docs_zink/zink_spec`, each named
as the rule it pins, beside the 19 stored pictures of its example plots (@zink-spec).

== Which crates are ports

*Only `zink_d3` and the schemes of `zink_palette` are ports of d3, line by line.* `zink_d3` follows
d3-array, d3-axis, d3-brush, d3-color, d3-dispatch, d3-drag, d3-format, d3-interpolate, d3-path,
d3-scale, d3-shape, d3-time, d3-time-format, d3-timer, d3-zoom, internmap and d3-ease, and its
comments cite d3’s files and lines. Its tests include d3’s own suites, translated, in
`docs_zink/zink_d3/d3/`. Beside the port it has rules of its own: the tick rules of symlog, logit and
asinh scales follow matplotlib's locators, and time is jiff's, with the zone as a parameter.
`zink_palette`'s sequential, diverging and cyclical schemes are d3-scale-chromatic's code and
tables; its categorical palettes are d3’s, seaborn's, and Okabe and Ito's. Every other crate is
rustd3’s own design: it takes conventions from matplotlib and seaborn (themes, margins, legends) but
ports no code.

== Licences

Every crate's manifest says `license = "MIT OR Apache-2.0"` through the workspace, but
`zink_fonts`, whose manifest points at its own `LICENSE`. The licence files each crate carries
beside its manifest:

#table(
  columns: (40mm, 1fr),
  align: left,
  [*Crates*], [*Licence files*],
  [`zink_d3`, `zink_palette`, `zink_figure`], [`LICENSE-MIT`, `LICENSE-APACHE`, and `LICENSE-d3`:
    d3’s ISC notices for the seventeen modules above, and those of d3-scale-chromatic and
    ColorBrewer for the schemes],
  [`zink_series`, `zink_list`, `zink_text`, `zink_svg`, `zink_raster`, `zink_pdf`, `zink_iced`],
    [`LICENSE-MIT`, `LICENSE-APACHE`],
  [`zink_fonts`], [`LICENSE` (the crate's code under MIT or Apache-2.0, and the fonts' licences),
    `LICENSE-MIT`, `LICENSE-APACHE`, `LICENSE-DejaVu`, `LICENSE-NewCMMath.txt`],
  [`zink_spec`], [none yet; its manifest takes the workspace's licence line],
  [`zink_testkit`], [none; it is not published],
)

`LICENSE-d3` and `zink_fonts`'s `LICENSE` still say rustd3-core and rustd3-fonts. *Three notices
are missing*, and adding them is a follow-up:

- seaborn's palettes: `DEEP` and `COLORBLIND` in `zink_palette`, and `MUTED`, `PASTEL`, `BRIGHT`
  and `DARK` in `zink_figure::theme::palette`;
- quickselect, after mourner/quickselect under the ISC licence, in `zink_d3`'s
  `array/quickselect.rs`, whose first line names it;
- Observable Plot's hexagon, `Symbol::Hexagon` in `zink_d3`'s `shape/symbol.rs`.

== What stayed in rustd3

#table(
  columns: (55mm, 1fr),
  align: left,
  [*Part*], [*Why*],
  [the facade crate `rustd3`], [the Zink crates are named directly],
  [`rustd3-derive`, and with it `#[derive(Interpolate)]`], [one example and eleven doc examples used it],
  [benchkit and `bench_all`], [decided; only the example figures the tests share came along, as `docs_zink/zink_figure/gallery`],
  [tiny-skia: `raster/skia.rs` and its test], [vello_cpu replaced it],
  [the iced examples `update_pattern` and `readme_plot`, with their tests], [they need the derive crate and the README],
  [READMEs, CHANGELOG and rustd3’s guide], [Zink has this handbook only; the guide is the source of its chapters],
)

Nothing else was left behind. The tests that stayed are those of these parts: of rustd3’s 3,816,
101 unit tests (benchkit's 95 and the derive crate's 6), 27 integration tests and 14 doc examples.

== After the move

None of these is a copy, so each will be its own commit.

#table(
  columns: (70mm, 1fr),
  align: left,
  [*Follow-up*], [*Size*],
  [crate docs that still describe rustd3], [the six crates of the table above, and a few comments],
  [seaborn's four palettes from `zink_figure::theme::palette` into `zink_palette`], [90 lines; one import changes in `zink_spec`],
  [the three missing licence texts], [seaborn, quickselect, Observable Plot],
  [unit tests out of `src`, files over 400 lines, lines over 100 characters], [measured above; each is a rewrite, not a copy],
  [the three lints of each crate root into the shared table], [if polaroid's crates pass them],
)
