// The chapter of care: what was checked in each crate, what was measured, and its licences.
#import "../docs_polaroid/figures.typ": *

#show table: set text(size: 8.5pt)
#show table: set par(justify: false)

= How carefully each crate was looked over <zink-care>

Zink's crates are not all written to one standard. This chapter shows, crate by crate, where
each stands.

#note(kind: "Read this first")[
  *Every crate is checked the same way, and only `zink_spec` was reviewed.* Each is formatted
  with the workspace's rustfmt and clean under the shared clippy table, with clippy on all targets
  giving no warning, and its tests pass. No crate but `zink_spec` was reviewed by a person against
  polaroid's code standard: unit tests inside `src`, long files and doc comments of several lines
  are accepted as they are. The numbers below say where the code differs from that standard, not
  whether it is right.
]

== What is measured

Lines are source lines under `src`, after polaroid's rustfmt, without the tests in `docs_zink`.
The next three columns count where the code departs from polaroid's code standard: files over
400 lines, unit tests inside `src`, and lines over 100 characters.

#table(
  columns: (1fr, 25mm, 25mm, 25mm, 25mm),
  align: (left, right, right, right, right),
  [*Crate*], [*Lines*], [*Files over 400 lines*], [*Unit tests in `src`*], [*Lines over 100*],
  [`zink_fonts`], [104], [0], [0], [0],
  [`zink_d3`], [22,251], [6], [48], [65],
  [`zink_palette`], [2,064], [0], [0], [0],
  [`zink_series`], [2,936], [2], [17], [1],
  [`zink_list`], [2,918], [1], [8], [0],
  [`zink_text`], [1,853], [0], [8], [3],
  [`zink_svg`], [804], [1], [2], [1],
  [`zink_raster`], [1,662], [2], [4], [0],
  [`zink_pdf`], [734], [1], [0], [0],
  [`zink_figure`], [33,973], [31], [161], [9],
  [`zink_iced`], [14,690], [8], [103], [4],
  [`zink_testkit`], [1,799], [0], [46], [2],
  [*All*], [*85,788*], [*52*], [*397*], [*85*],
)

With the tests, the examples and the test kit, Zink holds 199,081 lines of Rust in 655
files. The longest files are in `zink_iced`: `plot/state.rs` has 3,680 lines, `plot/area.rs` 1,422 and
`plot/state/gestures.rs` 1,168. Then comes `zink_figure`'s `theme/settings.rs` with 999. The 397
unit tests sit in 106 files; moving them out means making private items visible, or writing the
tests again through the public surface. The lines over 100 characters are all comments and strings,
which rustfmt does not wrap.

Every crate root but those of `zink_fonts`, `zink_spec` and `zink_testkit` sets three lints of
its own,
`clippy::must_use_candidate`, `clippy::return_self_not_must_use` and
`missing_debug_implementations`, and `zink_iced`'s also forbids unsafe code. The shared table
does not have them.

The workspace's table of lints refuses `unwrap`, and its `clippy.toml` allows it in tests
(`allow-unwrap-in-tests`): Zink's tests unwrap throughout, and a test that panics fails, which is
what a test is for. The setting holds for polaroid's tests too, which do not use it.

== The one crate that was reviewed

`zink_spec` is not in the table above. It was read against polaroid's code standard, and the
places where it fell short of that were fixed. It has 5,129 lines under `src` in 39 files, the longest of
233 lines; no unit test in `src`; no line over 100 characters; one doc comment of one line on each
unit; and no lint of its own at its root. Its 156 tests are in `docs_zink/zink_spec`, each named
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
Zink's own design: it takes conventions from matplotlib and seaborn (themes, margins, legends)
but ports no code.

== Licences <zink-licences>

A crate's manifest says `license = "MIT OR Apache-2.0"` through the workspace, with four
exceptions. `zink_fonts` points at its own `LICENSE`. The three crates that carry code or tables of
others add the licences of those: `zink_d3` says `(MIT OR Apache-2.0) AND ISC AND BSD-3-Clause`,
for d3, quickselect and Observable Plot under ISC and d3-ease under BSD; `zink_palette` says
`(MIT OR Apache-2.0) AND ISC AND Apache-2.0 AND BSD-3-Clause`, for d3-scale-chromatic,
ColorBrewer and seaborn; and `zink_figure` says `(MIT OR Apache-2.0) AND BSD-3-Clause`, for
seaborn's palettes. The licence files each crate carries beside its manifest:

#table(
  columns: (40mm, 1fr),
  align: left,
  [*Crates*], [*Licence files*],
  [`zink_d3`, `zink_palette`, `zink_figure`], [`LICENSE-MIT`, `LICENSE-APACHE`, and `LICENSE-d3`:
    d3’s ISC notices for sixteen of the modules above and the BSD notice of d3-ease, and those of
    d3-scale-chromatic and ColorBrewer for the schemes],
  [`zink_series`, `zink_list`, `zink_text`, `zink_svg`, `zink_raster`, `zink_pdf`, `zink_spec`,
    `zink_iced`],
    [`LICENSE-MIT`, `LICENSE-APACHE`],
  [`zink_fonts`], [`LICENSE` (the crate's code under MIT or Apache-2.0, and the fonts' licences),
    `LICENSE-MIT`, `LICENSE-APACHE`, `LICENSE-DejaVu`, `LICENSE-NewCMMath.txt`],
  [`zink_testkit`], [none; it is not published],
)

`LICENSE-d3` carries three notices more, for code and tables that are not d3's:

- seaborn's palettes, under its BSD licence: `DEEP` and `COLORBLIND` in `zink_palette`, and
  `MUTED`, `PASTEL`, `BRIGHT` and `DARK` in `zink_figure::theme::palette`;
- quickselect, after mourner/quickselect under the ISC licence, in `zink_d3`'s
  `array/quickselect.rs`, whose first line names it;
- Observable Plot's hexagon, under the ISC licence, `Symbol::Hexagon` in `zink_d3`'s
  `shape/symbol.rs`.

== Open work

#table(
  columns: (70mm, 1fr),
  align: left,
  [*Follow-up*], [*Size*],
  [seaborn's four palettes from `zink_figure::theme::palette` into `zink_palette`], [90 lines; one import changes in `zink_spec`],
  [unit tests out of `src`, files over 400 lines, lines over 100 characters], [measured above; each is a rewrite],
  [the three lints of each crate root into the shared table], [if polaroid's crates pass them],
)
