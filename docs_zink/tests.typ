// The chapter of tests: one test binary per crate, how to run them, and what they need of the machine.
#import "../docs_polaroid/figures.typ": *

#show table: set text(size: 8.5pt)
#show table: set par(justify: false)

= Tests <zink-tests>

Zink's integration tests live beside this handbook, in `docs_zink/<crate>/`, as polaroid's live
in `docs_polaroid/`; its unit tests are inside `src` (@zink-care). The crates but
`zink_spec` have 294 unit tests, 2,813 integration tests and 326 doc examples, and one
integration test is ignored. `zink_spec` has 156 integration tests.

== One test binary per crate

*Each crate that has integration tests has one test binary, named as the crate,* whose root is
`docs_zink/<crate>/main.rs`. Every manifest says `autotests = false` and names its binary itself:

#snip("../zink_figure/Cargo.toml", part("[[test]]", end: "path ="))

#table(
  columns: (28mm, 1fr),
  align: left,
  [*Test binary*], [*What it tests*],
  [`zink_fonts`], [the bundled fonts, parsed with ttf-parser],
  [`zink_d3`], [d3's own suites, translated, in `docs_zink/zink_d3/d3/`, and spot checks of values d3
    prints and of the rules where `zink_d3` departs from d3],
  [`zink_palette`], [every colour scheme against d3-scale-chromatic's values, and the categorical
    palettes against d3, seaborn, and Okabe and Ito],
  [`zink_series`], [recordings: storage, clocks, appends and M4, the index's answers checked against
    plain scans of the same samples],
  [`zink_figure`], [the figure model, fitting and layout; marks and thinning; drawing; the drawing
    list, its checks and its outputs; text],
  [`zink_spec`], [the rules of the plot spec, each on rows written as JSON: what `valid` and
    `plan` refuse, the rows of a plan collected with the streaming engine, the figures `draw`
    returns, and the example plots against their stored pictures],
)

*The tests of `zink_list`, `zink_list::lower`, `zink_svg`, `zink_raster`, `zink_pdf` and
`zink_text` run in the figure's binary,* in `docs_zink/zink_figure/` (`list.rs`, `lower.rs`,
`svg.rs`, `raster.rs`, `pdf.rs`, `text.rs` and the files beside them), since almost every one builds
its list through a figure. Those crates have no test binary of their own. The unit tests inside
`src` run with each crate's library, and the doc examples with its documentation.

*Everything runs from the top of the workspace, with `--workspace`, never `-p`,* as polaroid's
builds do. `cargo test --workspace --locked` runs every binary, the unit tests and the doc examples,
and takes about a minute once all is built. `cargo test --workspace --locked --test zink_figure`
runs the figure's binary alone, and `cargo test --workspace --locked --test zink_figure legend` its
tests whose names hold `legend`. A `--test` leaves the unit tests and the doc examples out.

== Every feature on

*Tests and examples run with every feature on, without a flag.* `zink_figure` names
itself under `[dev-dependencies]` with all its features, so a plain `cargo test --workspace`
compiles its tests with `png`, `pdf`, `gif` and `helpers`. A crate that depends on it still gets
only the features it asks for.

#snip("../zink_figure/Cargo.toml", part("[dev-dependencies]", end: "zink_figure = {"))

The test modules that need a feature still say so with `#[cfg(feature = …)]`, so the binaries also
build with fewer features.

== What the tests need of the machine

- *The PDF tests read each PDF back with poppler:* `pdftoppm` renders it, `pdftotext` extracts its
  text and `pdffonts` lists its fonts. Where poppler is missing, those tests fail with a message
  that names poppler-utils.
  #snip("../docs_zink/zink_figure/poppler.rs", part("//! poppler's tools", end: "poppler-utils."))

Four variables change what the tests do, and none is needed for a normal run:

#table(
  columns: (32mm, 1fr),
  align: left,
  [*Variable*], [*What it does*],
  [`ZINK_BLESS=1`], [writes the text snapshots that differ or are missing, in
    `docs_zink/zink_figure/snapshots`, instead of failing],
  [`ZINK_SPEC_PICTURES=1`], [writes the stored pictures of the example plots anew, in
    `docs_zink/zink_spec/pictures`, instead of comparing them byte for byte],
  [`ZINK_FUZZ=1`], [runs more cases in the property and fuzz tests, ten times as many through
    the test kit; meant for a release build],
  [`ZINK_TRACE=1`], [prints each case of the test kit's property tests before it runs, for a case
    that aborts or hangs instead of panicking],
)

== The test kit

`zink_testkit`, at `docs_zink/testkit`, is a crate for the tests only and is not published. It
gives the `Obs` values that d3's translated assertions and Zink's results are compared as, within
tolerances; fixtures' JSON read by pointer into them; pixel statistics for comparing rasters;
exact text snapshots; time zones from jiff's bundled database; and hostile inputs for property
tests. It depends on no Zink crate, so every crate can take it as a dev-dependency.

== The examples

The examples are cargo examples of `zink_figure`, with their files in
`docs_zink/zink_figure/examples`.

#table(
  columns: (34mm, 1fr),
  align: left,
  [*Example*], [*What it writes or shows*],
  [`trace` (`zink_figure`)], [`trace.svg` and `trace.png`: three channels of a million samples each,
    thinned at draw time],
  [`scatter` (`zink_figure`)], [`scatter.svg` and `scatter.png`: 5,600 points in three palette keys,
    three markers commands],
  [`wheels` (`zink_figure`)], [the wheel figure at 960 × 760, with its legend below the grid or in a
    panel, in any of seaborn's presets],
  [`presets` (`zink_figure`)], [every chart of `helpers::chart`, as SVG and PNG],
)

The tests draw the figures of `trace`, `scatter` and `wheels` themselves, so what those examples
write is what the tests check: `docs_zink/zink_figure/gallery` holds the trace and the wheels,
which the examples include by path and the tests as a module, and the presets, which only the
`presets` example includes. The tests compile the scatter from its example's file. Each example of
`zink_figure` writes
into the directory given on its command line, as in
`cargo run --locked --example trace -- <directory>`.
