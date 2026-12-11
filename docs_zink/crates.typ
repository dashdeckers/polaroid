// The chapter of the crates: Zink's two levels, its twelve crates and the test kit, and what each uses.
#import "../docs_polaroid/figures.typ": *

#show table: set text(size: 8.5pt)
#show table: set par(justify: false)

// Draws a crate as a box in a picture: its name above what it holds.
#let crate-box(pos, name, what, ..args) = node(
  pos, named(raw(name), what),
  stroke: 0.8pt + accent, fill: accent.lighten(86%), corner-radius: 3pt, inset: 5pt, ..args,
)

// The crates and what each needs, but `zink_d3`, which the box at the bottom names.
#let zink-crates = drawing(
  spacing: (5mm, 9mm),
  crate-box((2, 0), "zink_iced", [the `Plot` widget, \ `IcedPath`, pointer input], name: <iced>),
  crate-box((0, 0), "zink_spec", [the plot spec, \ over Polars], name: <spec>),
  crate-box((0, 1), "zink_palette", [colour schemes], name: <palette>),
  crate-box((2, 1), "zink_figure", [figures, marks, axes, \ legends, layout, GIF], name: <figure>),
  crate-box((4, 1), "zink_series", [recordings, M4], name: <series>),
  crate-box((0, 2), "zink_text", [labels, set by typst], name: <text>),
  crate-box((1, 2), "zink_svg", [SVG], name: <svg>),
  crate-box((3, 2), "zink_raster", [pixels, PNG], name: <raster>),
  crate-box((4, 2), "zink_pdf", [PDF], name: <pdf>),
  crate-box((0, 3), "zink_fonts", [the bundled fonts], name: <fonts>),
  crate-box((2, 3), "zink_list", [the drawing list, \ lowering], name: <list>),
  node((4, 3), named(raw("zink_testkit"), [for tests only]), stroke: (paint: faint, thickness: 0.6pt, dash: "dashed"), corner-radius: 3pt, inset: 5pt),
  crate-box((2, 4), "zink_d3", [d3 in Rust: scales, shapes, formats, time, colour and interaction; \ used directly by `zink_palette`, `zink_list`, `zink_text`, `zink_figure`, `zink_spec` and `zink_iced`],
    enclose: ((0, 4), (4, 4)), name: <d3>),
  edge(<iced>, <figure>, "--|>", [`figure`], label-side: left),
  edge(<iced>, <series>, "-|>"),
  edge(<spec>, <figure>, "-|>"),
  edge(<spec>, <palette>, "-|>"),
  edge(<figure>, <palette>, "-|>"),
  edge(<figure>, <series>, "-|>"),
  edge(<figure>, <text>, "-|>"),
  edge(<figure>, <svg>, "-|>"),
  edge(<figure>, <raster>, "--|>", [`png`], label-side: left),
  edge(<figure>, <pdf>, "--|>", [`pdf`], label-side: left),
  edge(<figure>, <list>, "-|>"),
  edge(<text>, <fonts>, "--|>", [`fonts`], label-side: right),
  edge(<text>, <list>, "-|>"),
  edge(<svg>, <list>, "-|>"),
  edge(<raster>, <list>, "-|>"),
  edge(<pdf>, <list>, "-|>"),
)

= How Zink is put together <zink-crates>

Zink is the plotting library of this workspace: twelve crates and a test kit. This chapter says what each crate holds and
which needs which; @zink-care says how carefully each was looked over.

== Two levels

Zink works at two levels.

- *The d3 level* is d3 in Rust: scales, ticks, axes, shapes, formats, time, colour, interpolation,
  arrays, recordings, zoom, brush, drag and animation. Everything is a plain value or a small state
  machine, and nothing draws by itself. Generators draw into a `PathContext` you choose, and your
  code owns the canvas, as with d3 in a browser.
- *The figure level* describes a whole figure (panels, marks, axes, legends, colorbars, a title, a
  theme) and turns it into a drawing list that every output renders: SVG, PNG, PDF, GIF, or the
  iced `Plot` widget.

Above both is the plot spec, `zink_spec`: a figure written as data over a Polars frame
(@zink-spec). It is the one crate that knows Polars.

Three crates of polaroid use Zink. `polaroid_plot` draws plots through `zink_spec`. `polaroid_gui`
sets the Typst of a note with `zink_text` and writes it as SVG with `zink_svg`. `polaroid_iced`
takes its fonts from `zink_fonts`. No crate of polaroid depends on `zink_iced`.

Two rules hold everywhere. *Time zones, locales and clocks are parameters:* no library code reads
the system's clock or zone. The workspace's `clippy.toml` refuses the calls that would, and the one
stated exception in Zink's library code is the `Plot` widget, which times its own renders for its
cost model (`zink_iced/src/plot/job.rs`). And *within a crate every public item has one path:*
a module re-exports what its private submodules hold, and the items of a public submodule, such as
`zink_d3::scale::transform`, are not re-exported beside it.

== The crates

#table(
  columns: (23mm, 11mm, 1fr, 40mm, 25mm),
  align: left,
  [*Crate*], [*Level*], [*What it is*], [*Zink crates it needs*], [*Features*],
  [`zink_fonts`], [figure], [DejaVu Sans and DejaVu Sans Mono, regular and bold each, and New
    Computer Modern Math, as bytes], [none], [none],
  [`zink_d3`], [d3], [d3’s scales, ticks, axes, shapes, formats, time, colour, interpolation,
    easing, arrays, keyed joins, zoom, brush, drag and animation, with d3’s semantics; it draws
    nothing itself], [none], [none],
  [`zink_palette`], [d3], [d3’s colour schemes, and the categorical palettes of d3, seaborn, and
    Okabe and Ito], [`zink_d3`], [none],
  [`zink_series`], [d3], [recordings of `f64` channels on one clock, and their M4 thinning by an
    exact index], [none], [none],
  [`zink_list`], [figure], [the drawing list, its check, and its lowering to what a backend draws;
    it exports `kurbo` and `peniko`], [`zink_d3`], [none],
  [`zink_text`], [figure], [labels as literal spans and typst markup, shaped by typst, and their
    cache], [`zink_d3`, `zink_list`; `zink_fonts` with `fonts`], [`fonts` (default)],
  [`zink_svg`], [figure], [SVG output], [`zink_list`], [none],
  [`zink_raster`], [figure], [rendering by vello_cpu, PNG encoding, and `SWEEP`, which `lower`
    takes], [`zink_list`], [none],
  [`zink_pdf`], [figure], [PDF output through krilla, with selectable text], [`zink_list`], [none],
  [`zink_figure`], [figure], [the figure model: panels, marks, axes, legends, colorbars, layout,
    themes, hit testing, GIF and the one-call charts], [`zink_d3`, `zink_palette`, `zink_series`,
    `zink_list`, `zink_text`, `zink_svg`; `zink_raster` with `png`; `zink_pdf` with `pdf`],
    [`fonts` (default), `png`, `pdf`, `gif` (turns on `png`), `helpers`],
  [`zink_spec`], [spec], [the plot spec: a plot as data whose channels are Polars expressions,
    its rules, the plan of one row a figure, and the figures and pictures drawn of the rows],
    [`zink_d3`, `zink_palette`, `zink_list`, `zink_svg`, `zink_raster`, and `zink_figure` with
    `fonts` and `png`], [none],
  [`zink_iced`], [both], [`IcedPath` and `pointer::Tracker` for the d3 level, the `Plot` widget for
    the figure level, and the bundled fonts as iced fonts], [`zink_d3`, `zink_series`; `zink_fonts`
    with `fonts`; `zink_figure`, `zink_list`, `zink_text` and `zink_raster` with `figure`],
    [`fonts` (default), `figure`],
  [`zink_testkit`], [tests], [at `docs_zink/testkit`: tolerant comparison, fixtures read by JSON
    pointer, pixel statistics, text snapshots, time zones and hostile inputs], [none], [none],
)

The table is read from the manifests. The crates sit at the top of the workspace, each in its own
directory, and take their version, edition, Rust version and repository from the workspace, and
their licence too unless they carry what is not theirs (@zink-licences). Two say
`publish = false`: `zink_testkit` and `zink_iced`. The other eleven are published on crates.io
at the workspace's version. `zink_iced` is not, because it needs an iced that is not released:
the workspace pins iced to a git revision, and crates.io takes no crate with a git dependency.
`zink_testkit` is for the tests only. The
features of `zink_figure`: `fonts` gives the bundled fonts and the calls that need no fonts from the
app (`Figure::draw` and the `save_*` calls); `png` renders and writes PNG through `zink_raster`;
`pdf` writes PDF through `zink_pdf`; `gif` writes animated GIFs and turns on `png`; `helpers` adds
the one-call charts. `zink_iced`'s feature `figure` turns on `zink_figure` with `png`.

The arrows show what each crate needs besides `zink_d3`; a dashed arrow is needed only with the
feature it names. *A crate needs only what it points at.* `zink_list` is where the figure level
meets: its whole surface is made of kurbo's and peniko's types, so it exports both crates, and a
caller names them as `zink_list::kurbo` and `zink_list::peniko`. `zink_figure` exports neither, nor
typst; typst is a dependency of `zink_text`, and a figure reaches it through that crate. The three
outputs know the list and nothing of figures. Not drawn: with `fonts`, `zink_iced` needs
`zink_fonts` for its iced fonts, and with `figure` it names `zink_list`, `zink_text` and
`zink_raster` directly beside `zink_figure`; and `zink_spec` names `zink_list`, `zink_svg` and
`zink_raster` directly.

#block(breakable: false, align(center, zink-crates))

Some needs run only from the tests, as dev-dependencies. `zink_d3`'s tests use `zink_palette` and
`zink_series`, and four of its doc examples draw a scale with a palette, while the real need runs
the other way: `zink_palette` needs `zink_d3`. One doc example of `zink_series` takes `jiff` from
`zink_d3`. `zink_testkit` is a dev-dependency of `zink_d3`, `zink_palette`, `zink_series`,
`zink_figure` and `zink_iced`. `zink_iced`'s tests and examples use `zink_palette`. `zink_figure`
and `zink_iced` each name themselves with every
feature, so that their tests and examples run with every feature on (@zink-tests).

== Where the files are

Each crate keeps its source in `zink_<name>/src` beside its manifest and its licence files. Its
tests are in `docs_zink/<crate>/`, beside this handbook, with their fixtures and snapshots: one
test binary per crate, whose root is `main.rs`. The examples of `zink_figure` are in
`docs_zink/zink_figure/examples`. The figures of `trace`, `wheels` and `presets` are in
`docs_zink/zink_figure/gallery`, and the tests draw the trace and the wheels from there. The
examples of `zink_iced` are in `docs_zink/zink_iced/examples`. The test kit is the crate at
`docs_zink/testkit`. Each crate has a README of one sentence that says what it holds. This
handbook is Zink's documentation beside them and the API documentation that `cargo doc` writes
from the code.
