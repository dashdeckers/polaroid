// The chapter of use: how a figure is built, drawn and shown, and how the d3 level is used alone.
#import "../docs_polaroid/figures.typ": *

#show table: set text(size: 8.5pt)
#show table: set par(justify: false)

// Shows code written in this chapter rather than read from a file, marked as such below it.
#let written(body) = block(breakable: false, below: 1.2em, {
  body
  v(-0.7em)
  align(right, text(size: 7pt, fill: faint)[written here and not compiled; its paths are checked against the source])
})

= Using Zink <zink-use>

How the pieces fit, section by section. Most examples are read from Zink's examples and tests, so
they compile and cannot drift; the file each comes from is named below it. Two short examples are
written here; each says so below it.

== Building a figure

A figure is built in four moves: make scales into handles, put marks and axes on panels, set what
the figure shares (title, theme, locale, legends), then draw or save it. The `scatter` example
draws three clusters of points: `x` and `y` are fitted to every mark that uses them, and the colour
scale is kept as given. `fig.title(text)` would add a title.

#snip("../docs_zink/zink_figure/examples/scatter.rs", part("let mut fig = Figure::new();", end: "    fig"))

`fig.fit_with(scale, fit)` chooses how a handle follows its data (`zink_figure::scale::Fit`):
`All` (every value, the default), `Window(span)` (the newest `span` of x, for live data), `Visible`
(y fitted to what the x handles show) or `Middle(share)` (the middle `share` of the values, so
outliers do not squeeze the rest). A mark keeps a value at the edge of its fitted domain with
`Fits::stick`, as matplotlib's sticky edges do (bars start at 0).

`fig.check(size)` lays the figure out without drawing and returns the `check::Issue`s that will not
read well (labels that do not fit, marks with nothing to draw), so a test can assert that a figure
fits.

`fig.facet(Cell::new(r, c), other, Share::Scales)` takes a figure built on its own in as panels of
a grid: a plot drawn once per facet. Its marks, axes, legends, zooms and brushes keep their scales
wherever those went in the table. With `Share::Scales` a scale its axes, zooms or brushes are on,
at a table position an earlier facet filled with one of its type, becomes that scale, fitted to
every facet and zoomed together, and inner axes drop their tick labels; palettes, and with them
each facet's inset legends, stay its own, and a slot legend the facets bring is kept once with
every facet's keys. `Share::X` shares only the scales across the plot areas and `Share::Y` only
those up them, as matplotlib's `sharex` and `sharey`; `Share::None` keeps every scale the facet's
own. Its title becomes its panel's, and `fig.handle(h)` is the figure's own handle for a facet's
`h`. `other.take_title()` lifts a plot's title to the grid instead, `get_locale()` reads its
locale, and `get_extent()` gives the rows and columns its panels reach, the step to the next facet's
cell. `panel.row_title(t)` on a row's last panel labels the row at its side, as seaborn's margin
titles, and `.share_label(true)` on the facets' axes writes one axis title for the row or column.

== Scales and axes

Every scale kind has a constructor in `zink_d3::scale` (`linear`, `log`, `pow`, `sqrt`, `symlog`,
`logit`, `asinh`, `band`, `point`, `ordinal`, `sequential`, `diverging`, `quantize`, `quantile`,
`threshold`, `identity`) or `zink_d3::time` (`time(zone)`, `utc()`). Continuous scales take
`.nice(count)`, `.clamp(on)`, `.interpolate(…)` and `.unknown(…)` as d3’s do. A scale used as a
figure handle gets its domain from the figure when fitted, and its range from the panel it is drawn
on. A handle's type is its scale's, so a transform chosen at run time goes through
`scale::AnyContinuous::from(scale::log())`, which is one type for every transform.

At the d3 level an axis is a drawing. It draws its domain line and tick marks into any
`PathContext`, here a test's recorder (`path::svg(|p| bottom.draw(p))` gives the same as SVG path
data), and gives its labels as positions and strings for your own text:

#snip("../docs_zink/zink_d3/axis.rs", item("drawn"), item("a_bottom_axis_draws_its_domain_ticks_and_labels_below"))

At the figure level an axis is a value placed on panels: `axis::bottom(x)`, `left`, `top`, `right`,
with `.label(text)`, `.ticks(count)`, `.values(…)`, `.minor(on)`, `.format(spec)` and
`.rotate(…)`; grid lines are the theme's. `.group(f)` names each tick's group and labels each run of
neighbours once, past the tick labels, and `axis::Nested(outer, inner)` is a key of two levels for a
band scale. Band and point axes label their keys through `Display`. An axis whose handle a panel
further out on its side also shows is inner: it loses its tick labels and title, and
`.keep_label(true)` keeps the title, as matplotlib's `sharex` does. `.share_label(true)` draws one
title for the titled axes on one side whose panels are neighbours on one grid line and whose titles
are equal, whatever their handle, as matplotlib's `supxlabel` and `supylabel` do for a grid. It is
centred on the row or column, past the farthest tick labels; titles that differ are each centred on
their own panels. In a grid, inner axes whose title an axis further out repeats leave it to that
axis, as seaborn's `FacetGrid` and matplotlib's `label_outer` do.

== Marks

Every mark is a function of `zink_figure::mark`.

#table(
  columns: (42mm, 1fr),
  align: left,
  [*Mark*], [*What it draws*],
  [`dots(points, x, y)`], [markers, with per-point size and colour channels (`size_by`, `fill_by`),
    dodge and jitter; `.symbol(Symbol::Diamond)` for d3’s symbols (`zink_d3::shape::Symbol`) and
    `.hollow(true)` for outlines],
  [`line(points, x, y)`], [a polyline with a `shape::Curve`; recordings are thinned (see
    "Performance"); `.opacity(a)` makes it translucent],
  [`area(rows, x, y)`, `ribbon`, `ribbon_series`], [filled areas between a baseline and a line, or
    two lines],
  [`bar_y`, `bar_x`, `bar_y_spans`, `bar_x_spans`], [bars from a base to each value, or spans, on a
    band scale; `.dodge()` groups them],
  [`rect(rows, x, y)`], [rectangles `([x0, x1], [y0, y1])` in data coordinates, on any position
    scales; `.stroke(palette, key)` outlines them, `.stroke_width(px)` sets how wide;
    `.fill_color(c)` and `.stroke_color(c)` take a fixed colour; `.opacity(a)` makes fill and
    outline translucent],
  [`histogram(values, x, y)`], [counts of values per key or per bin (`mark::Bins`: d3’s nice bins,
    `Nice(n)`, or a count of equal ones, `Count(n)`)],
  [`density_y(values, y, w)`, `density_x`], [a Gaussian kernel density estimate
    (`zink_figure::stats::Kde`, Scott's bandwidth)],
  [`image(grid, x, y, colour)`], [a grid of values as a raster heatmap through a colour handle],
  [`note(at, text, x, y)`], [a label at a data position; `.size(px)`, `.bold(true)` and
    `.font(family)` set its text; `.avoid(Avoid::Step)` steps aside for the notes before it,
    `Avoid::Drop` leaves it out],
  [`rule_x(value, x)`, `rule_y`], [a reference line across the plot area, or from one value of the
    other axis to another with `.span(x, [from, to])`; `.label(text)` names it,
    `.label_at(Place::Start)` and `.label_offset(dx, dy)` move the name, `.label_size(px)` sizes it;
    `.opacity(a)` makes line and name translucent],
  [`span_x(rows, x)`, `span_y`], [bands `[x0, x1]` across the whole plot area, as matplotlib's
    `axvspan`: a rect whose other edges are left open, fitting `x` alone; `.fill(palette, key)` and
    `.fill_color(c)` colour them, `.opacity(a)` makes them translucent],
)

Dots, lines, areas, ribbons, bars, rects and images say what their items are with
`.tip(|i| words)`: a name and a value per line for item `i` (an image's cell, row × cols + column),
asked for only when the item is hovered or read (`Figure::tip(panel, mark, index)` for a
`hit::Hit`, the field `tip` of a `hit::Reading` in a readout, and the `Plot` widget's hover). A
histogram says each bar from its ends and count, `.tip(|[a, b], n| words)`.

Areas, bars, densities and histograms take a `hatch::Hatch`. A density over more than 10,000 values
is estimated from linearly binned values convolved with the kernel, within a relative 1e-3 of the
exact sum and about a hundred times faster on a million values; below that it is exact.

With the `helpers` feature, `zink_figure::helpers` composes these into one-call charts:
`helpers::chart` (`line`, `scatter`, `bar`, `area`, `pie`, `heatmap`, each ending in `.figure()`,
`.save_svg(path)` or `.save_png(path, scale)`; `line(..).key(name)` and `area(..).keys(names)` name
the series the legend shows), `helpers::stats` (box plots, violins, ECDF, error bars, histogram
options, with the statistics as pure functions), `helpers::labels` (value labels),
`helpers::legend` (size and colour legends) and `helpers::subplots`. Each helper is ordinary code
over the public API, written to be copied and changed. The `presets` example writes every chart of
`helpers::chart`.

== Text, math and labels

Every label is a `zink_text::Text`: literal spans and typst markup, with explicit `\n` line breaks.
A panel title of several lines keeps its last baseline on its row's and takes room above for the
others, so a facet's title can name its value on a line of its own. A span is written as typst
markup, and markup goes in as it is:

#example("../docs_zink/zink_figure/text.rs", "a_filled_span_wraps_its_literal_in_text", "raw_markup_is_inserted_verbatim")

A `&str` or `String` converts into a literal `Text`. typst shapes each batch of new labels in one
document; shaped labels live in the figure's cache (`zink_figure::cache::Cache`), keyed by text and
style, so a redraw shapes only labels it has not seen. Without the `fonts` feature the app supplies
fonts through `zink_text::Fonts::with`. Tick labels are written through the figure's locale; axes
drop labels that would collide, keeping a regular stride. Outside a figure,
`zink_text::draw(markup, &fonts)` draws a typst snippet as a drawing list of its own size, for an
icon. Text is set in the fonts' first family, DejaVu Sans with the bundled fonts, and `raw` markup
in DejaVu Sans Mono (`zink_fonts::SANS` and `MONO`); `Theme::font` and `Theme::mono` choose others,
and a note (`.font(family)`) or a span (`span(s).font(family)`) its own.

== Legends and colorbars

#written[
```rust
use zink_d3::scale;
use zink_figure::Figure;
use zink_figure::colorbar::{Extend, colorbar};
use zink_figure::legend::{Inset, Slot, legend};

let mut fig = Figure::new();
let source = fig.scale(scale::ordinal(["accel x", "accel z"], zink_palette::COLORBLIND));
let heat = fig.scale(scale::sequential([0.0, 80.0], zink_palette::viridis));
fig.legend(Slot::Bottom, legend(source).title("source"));
fig.legend(Slot::Right, colorbar(heat).title("temp [°C]").extend(Extend::Both));
fig.panel(0, 0).legend(Inset::TopLeft, legend(source));
```
]

A figure slot (`Slot::Top`, `Bottom`, `Left`, `Right`) sits outside the grid, centred on the plot
areas beside it; a panel inset sits in a corner. Guides in one slot stack outward in the order they
are added. `legend(h).label_size(px)` sizes the entries, as matplotlib's
`legend(prop={"size": …})`, and the legend's spacing with them; `.font(family)` sets its family
apart from the theme's (mono, so padded names and counts line up); `.frame(Frame::Round)` draws
matplotlib's rounded box (`Frame::Square`, an inset's default, and `Frame::Off`, a slot's). A
colorbar of an ordinal palette, or a legend of a continuous scale, does not compile. Each key's
swatch is what its marks draw: a line at the opacity a translucent line is drawn at, a dot, or a
square that repeats a hatch and the opacity a translucent area, ribbon, density, rect or span fills
at (an error band's square is as pale as the band; a key several marks fill or stroke takes the most
opaque).

== Layout and sizes

Sizes are logical px; a raster output multiplies them by its device scale
(`save_png(path, size, 2.0)` writes twice as many pixels each way). The grid splits the figure by
weights after fixed reaches, gaps and padding, and a panel can span tracks:

#snip("../docs_zink/zink_figure/layout.rs", item("attached_panels_of_a_bare_grid_share_pixel_ranges_exactly"), item("spanning"))

`em` is the tick-label size, so gaps scale with the theme. Panels of one column share their plot
area's `x` and width exactly, and panels of one row their `y` and height. On the screen every
labelled vertical axis keeps room for two more digits past its labels, so a zoom does not move the
plot area; `fig.axis_room(n)` sets that room for every target, so a PNG and the live widget lay out
alike. The room still follows the labels; to line up the plot areas of separate figures,
`fig.gutter(Orient::Left, px)` fixes the room beside every plot area on a side
(`zink_d3::axis::Orient`).

== Themes

A theme is built as seaborn builds one, from a style, a context, a palette and a font scale, plus
how fitted domains end:

#example("../docs_zink/zink_figure/theme.rs", "the_builder_example_of_themes_sets_the_figures_theme")

Styles are seaborn's (`DarkGrid`, `WhiteGrid`, `Dark`, `White`, `Ticks`), contexts scale every size
at once (`Paper`, `Notebook`, `Talk`, `Poster`), and the palettes of `theme::palette` are seaborn's,
d3’s, and Okabe and Ito's. `Theme::default()` is Zink's own: `Ticks` at `Notebook`, the colourblind
palette and
margins of 5 %. `.background(c)`, `.panel(c)` and `.ink(c)` recolour the figure, its plot areas and
its text, which makes a dark figure. `.tick_length(px)` and `.tick_width(px)` size the major tick
marks at any context (matplotlib's are 3.5 by 0.8 pt), and minor ticks in proportion. Marks of your
own read the theme through `Theme::get_color`, `get_line_width` and the other readers.

== Time, zones and locales

Instants are `jiff::Timestamp` (re-exported as `zink_d3::jiff`), and every operation that needs a
calendar takes a `jiff::tz::TimeZone`: intervals (`zink_d3::time::Interval`, d3-time's plus
microseconds and nanoseconds), ticks, time scales and formats. Arithmetic on instants is in `i128`
nanoseconds, never through an `f64` epoch.

#written[
```rust
use zink_d3::jiff::Timestamp;
use zink_d3::jiff::tz::TimeZone;
use zink_d3::time;

let day: [Timestamp; 2] = ["2026-10-28T00:00:00Z".parse()?, "2026-10-29T00:00:00Z".parse()?];
let t = time::time(TimeZone::get("Europe/Berlin")?).domain(day).range([0.0, 960.0]);
let label = time::format("%H:%M").format(t.invert(480.0), &TimeZone::UTC);
```
]

A time axis labels its ticks by climbing the locale's ladder (`time::Ladder`): the neutral `Iso`
ladder writes `2026-03`, `03-08`, `12:00`; d3’s ladder writes `March`, `Mar 08`. Set the figure's
locale with `fig.locale(zink_d3::locale::Locale::EN_US)`. Every constant but `EN_US` keeps the ISO
ladder, and `Locale::DE_DE.ladder(time::Ladder::D3)` writes d3’s.

== Outputs and their settings

#table(
  columns: (13mm, 25mm, 1fr, 1fr),
  align: left,
  [*Output*], [*Feature of `zink_figure`*], [*Call*], [*Notes*],
  [SVG], [always (`fonts` for `save_svg`)], [`fig.save_svg(path, size)`,
    `zink_svg::write(&list, &options)`], [text as glyph outlines defined once and reused, or
    `<text>` (`zink_svg::Text`)],
  [PNG], [`png`], [`fig.save_png(path, size, scale)`, `zink_raster::png::encode`], [vello_cpu at
    any device scale; `zink_raster::Settings` picks threads and SIMD],
  [PDF], [`pdf`], [`fig.save_pdf(path, size)`, `zink_pdf::write(&list, &options)`], [one page in
    points; text selectable in subset fonts],
  [GIF], [`gif`], [`gif::Writer::new(file, size, scale, repeat)`, `.frame(&fig, delay)`], [one cache
    for the sequence, so repeated labels are shaped once],
  [your own], [always], [`fig.draw(size)`, a `zink_list::List`], [lower it with
    `lower::lower(&list, caps, raster)` for what your backend draws],
)

What `save_svg` does, step by step, as a test does it: draw the list, lower it for SVG's
capabilities with `zink_raster::SWEEP` for sweep gradients, and write it.

#example("../docs_zink/zink_figure/draw.rs", "svg_of_scatter")

A figure is drawn for a `zink_figure::Target`: `Vector` (SVG, PDF), `File { scale }` (PNG, GIF) or
`Screen { scale }` (the widget). The target sets how finely lines are thinned and whether geometry
snaps to device pixels. `fig.draw_with(&mut cache, size, target, &held)` draws with a cache you keep
between frames.

== The d3 level in an iced canvas

`zink_iced::path` turns d3 drawing into an iced `canvas::Path`; the app writes the axis labels with
iced's own text. The `canvas` example of `zink_iced` is a whole app; its draw function, in part:

#snip("../docs_zink/zink_iced/examples/canvas.rs", part("let x = scale::linear()", end: "vec![frame.into_geometry()]"))

For interaction, keep a `zink_iced::pointer::Tracker` in the program's state and pass it every
event with the bounds and cursor: `tracker.translate(event, bounds, cursor)` returns
`zink_d3::interact::Pointer` input in the area's own coordinates, which `interact::Zoom::handle`,
`BrushX`, `BrushY` and `interact::Drag` take. They return the new transform or selection;
`interact::Rescale` applies a zoom transform to a scale (`scale.rescale_x(&transform)`). Time comes
only from `RedrawRequested`, so a program returns `Action::request_redraw()` while
`tracker.wants_redraw()`. A program captures the presses it handles, since iced selects text from a
press no widget captured and redraws every frame until its release. The `focus_context` example is
a complete app; its detail view zooms and pans this way:

#snip("../docs_zink/zink_iced/examples/focus_context/app.rs", part("let plot = plot(bounds);", end: "and_capture()"), item("waiting"))

`anim::Animated` and `anim::Marks` of `zink_d3` are sampled at the instants the app passes in,
`anim::Instant` (`web_time`'s: std's on native targets, iced's `time::Instant`, and a working clock
on wasm).

== The `Plot` widget

An app calls `Plot::new(fig)` in `view` and builds the figure again every time its state changes:
the widget keeps its own state (the figure cache, rendered tiles, the domains of handles nobody
listens to) in iced's widget tree. An app that keeps a figure (a `Figure<'static>`) lends it, `Plot::new(&self.fig)`
(`zink_iced::plot::Source`), and it shows at every redraw without being built again. The widget
needs `zink_iced`'s feature `figure`.

- *Zoom and pan.* `panel.zoom_x(handle)` and `zoom_y` say which handles a panel's gestures move. A
  wheel over a plot area zooms them around the cursor, a wheel over an axis zooms that axis alone, a
  left-button drag pans, a double click returns them to their fitted domains.
- *Owning a domain.* `Plot::on_change(handle, |domain| message)` sends the new domain once per
  frame; the app then builds the figure with that domain (`fig.scale(scale.domain(window))`).
  Handles without a listener keep the widget's domain across rebuilds.
- *Brush.* `panel.brush(brush::x(handle))` makes a drag over the plot area brush instead of pan;
  `Plot::on_brush` publishes the selection, and `brush::x(over).sets(target)` makes the selection
  the target's domain (focus and context).
- *Hover.* The crosshair and highlight are drawn over the images and render nothing;
  `Plot::on_hover` reports the nearest drawn point (`plot::Hover`) from a hit index of the last
  drawing list (`zink_figure::hit`), with what its mark says of it (the field `tip` of `Hover`).
  `Plot::crosshair(false)` and `highlight(false)` turn them off. `Plot::on_readout` reports every
  line, area, ribbon edge and bar of the panel under the pointer at its x, and the image cell under
  it (data x and y, label, colour, the item and what its mark says of it), with the x and each
  value written as their axes write their ticks, an instant to the pixel (`Figure::read`), for a
  readout of all curves.
- *Live data.* Append to a `zink_series::Recording` and rebuild the figure; the hashes of the
  drawing list's parts are the dependency tracker, so only the cells the new data touched render.
  `Fit::Window(span)` on x follows the newest data in whole device columns.
- *Render modes and threads.* Changed tiles render inline while the cost model says they fit half
  the frame budget, the rest on a pool of `Plot::threads(n)` threads (default: the available
  parallelism minus one, 1 to 8); `Plot::render(Render::Inline)` or `Render::Worker` forces a path.
  Without a window (iced's test simulator) `Auto` renders inline. Results land newest first, and an
  older result never replaces a newer image.
- *Scale factor.* The widget renders for the window's scale factor; `Plot::scale_factor(k)` sets it
  where the host reports none (iced's test simulator snapshots at 2 and reports none). A host that
  draws the widget under a scaling transformation, such as a pan-and-zoom surface, passes the scale
  to `Plot::magnification(z)`, and the widget renders at the factor times `z`.
- *Panics.* A figure's own code (a tick format, a mark of your own) runs whenever the widget
  resolves and draws it. A panic there is caught: the widget shows its text in the plot's place and
  `Plot::on_panic` hears it once. Nothing of that figure runs again until the widget is given a
  figure of another id (`Figure::get_id`), one built again rather than the same one lent anew.
- *Diagnostics.* `Plot::probe(probe)` reports every frame, `Plot::caching(Caching::Verify)` checks
  the tile cache, and `Plot::revision(n)` renders everything again once, for a change the hashes
  cannot see (an image's pixels replaced in place).

== Performance

- *Text* is shaped once per label and style and cached; a redraw sends only new labels to typst, in
  one batch.
- *Thinning.* A `line` over a `zink_series::Series` view of a recording on an x scale with an index
  bridge (`zink_figure::scale::Indexed`) is thinned at draw time with M4: per column, the first,
  last, least and greatest sample, from an index that grows with each append. One column per device
  pixel on screen, four per device pixel for PNG and GIF, four per list pixel for SVG and PDF.
  Drawing costs what the output shows, not what the recording holds, and every extreme survives.
  Owned points and slices are drawn as given. The `trace` example draws three channels of a million
  samples each this way.
- *Tiles.* On a pan by whole device pixels a plot area's tiles move unchanged, and only the column
  entering the ring renders (one per 256 px). A zoom begins a new grid and shows previews until the
  sharp tiles land; a burst of wheel steps keeps only the newest step's renders queued.
- *The pool.* Each pool thread owns a single-threaded vello_cpu renderer, so renders never
  oversubscribe the cores; the pool is the widget's only parallelism.
- *Stamping.* On screen, a markers command of 10,000 points or more is composited from precomputed
  coverage stamps at eighth-pixel phases (`zink_raster::Renderer::splat`), within 32/255 of the
  filled markers and several times faster; files always fill every marker.
- *Software renderer.* iced's vello_cpu renderer draws the widget's tiles and previews as wgpu
  does, each image on its device pixels. When measured, a software frame at 1600 × 1000 cost
  10 to 30 ms at factor 1 and 25 to 115 ms at factor 2; a zoom's latency there is bounded by the
  wheel burst, since no frame of a burst is sharp until the burst pauses.
- *Known limit.* The figure is resolved and its drawing list built on the UI thread, so panning a
  scatter of a million points is bound by list building.

== Errors

Every fallible call returns a typed error carrying what was rejected; nothing returns
`Result<_, String>`.

#table(
  columns: (60mm, 1fr),
  align: left,
  [*Error*], [*From*],
  [`zink_d3::format::InvalidFormat`], [a d3-format specifier that does not parse],
  [`zink_d3::color::ParseColorError`], [a CSS colour that does not parse],
  [`zink_series::Error`], [an explicit x out of order, channels of the wrong length or count, an
    invalid period],
  [`zink_d3::path::Error`], [an arc with a radius below zero],
  [`zink_figure::Error`], [`save_svg`, `save_png`, `save_pdf`: the file, the list, the render or the
    PDF],
  [`zink_list::Error`], [a list that fails `zink_list::check` (unbalanced groups, a glyph run
    outside the font table, a coordinate that is not finite)],
  [`zink_figure::mark::Error`], [data a mark cannot draw, such as a density of fewer than two
    values (reported by `fig.check`)],
  [`zink_text::Error`], [typst markup that does not compile],
  [`zink_spec::Error`], [a spec, a frame or a row the plot cannot draw: `at`, the JSON pointer of
    the field it is about, if one, and `why`],
  [`zink_raster::Error`, `zink_pdf::Error`, `zink_figure::gif::Error`], [an output that cannot
    render or write],
)

Marks never panic on bad data: values that are not finite are gaps, values a scale does not take
are skipped, and `fig.check(size)` lists what will not draw. Scale calls return `Option` where d3
returns `undefined` (`ordinal.apply(&key)`, `band.apply(&key)`), and `invert` returns NaN where d3
does.
