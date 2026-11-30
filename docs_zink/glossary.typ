// The chapter of words: what each concept of Zink is, and which type holds it.
#import "../docs_polaroid/figures.typ": *

= Glossary <zink-glossary>

What each concept is and which type holds it. The API documentation (`cargo doc --open`) has every
item's details; this chapter and the next are the map. Every path is written in full, from the
crate that holds it.

== The d3 level

*Scale.* A function from a domain to a range, as a value: built by consuming builders, read by
`apply`, `invert`, `ticks` and `tick_format`, never changed by a call. Continuous scales are
`zink_d3::scale::Continuous<T>` over a `scale::Transform`: one of `scale::transform` (`Identity`,
`Pow`, `Log`, `Symlog`, `Logit`, `Asinh`) or your own. `scale::Linear`, `scale::Log` and the others
name the scales over them, and `scale::AnyContinuous` picks the transform at run time. Time scales
are `zink_d3::time::Time`. Band, point, ordinal, identity, sequential, diverging, quantize,
quantile and threshold scales live beside them in `zink_d3::scale`.

*Domain, range.* The input and output intervals of a scale (`.domain([a, b])`, `.range([a, b])`,
read back with `get_domain` and `get_range`). For band and ordinal scales the domain is a list of
keys.

*Builders and readers.* A builder takes a setting's name and returns the value it was called on
with the setting changed (`.domain(d)`, and `with_precision(p)` on the types d3 reads as fields); a
method that returns a stored or configured value is `get_` and the name (`get_domain()`,
`Theme::get_line_width()`, `Specifier::get_precision()`), with or without a builder beside it.
Predicates are `is_`, `has_` or `wants_`, std's names (`len`, `iter`, `into_*`) mean what they mean
in std, and a method that computes keeps the name of what it gives (`bandwidth`, `ticks`,
`invert`).

*Tick.* A nicely rounded domain value a scale offers for labelling: `scale.ticks(count)`. The free
functions in `zink_d3::ticks` are d3-array's (`ticks`, `tick_step`, `nice`); `zink_d3::ticks::Set`
carries a scale's chosen ticks with their step.

*Tick rule.* How a scale places its ticks: `zink_d3::scale::TickRule`, d3’s for linear and log
scales and matplotlib's locators for symlog, logit and asinh. A transform states its own rule; the
building blocks are in `zink_d3::ticks` (`linear`, `log`, `decades`, `subdivide`, `transformed`).

*Format.* A number format compiled from d3-format's specifier mini-language:
`zink_d3::format::Format`, from `format::format(spec)`, `format::Locale::format(spec)`, or the
`zink_d3::fmt!` macro, which checks a literal specifier at compile time. Time formats are
`zink_d3::time::Format`, from `time::format("%Y-%m-%d")` or a time locale. `scale::TickFormat` is
the format a scale chooses for its ticks.

*Locale.* What labels are written in. `zink_d3::locale::Locale` has a number half
(`format::Locale`, d3’s formatLocale) and a time half (`time::Locale`, d3’s timeFormatLocale plus
the `time::Ladder` that tick labels climb). `Locale::NEUTRAL` writes SI style (a point, narrow
no-break space grouping, ISO dates) and is the default; `EN_US`, `DE_DE`, `FR_FR` and eight more are
constants.

*Generator.* A d3-shape value that turns geometry into path commands: `zink_d3::shape::Line`,
`Area`, `Arc`, `Pie`, `Stack`, `Symbol`, built by `shape::line()`, `shape::area()` and so on.
Generators take iterators of already scaled points; `shape::LineOf` adds d3’s accessors over a
slice of data.

*`PathContext`.* `zink_d3::path::PathContext`, d3’s canvas path interface (`move_to`, `line_to`,
`arc`, `bezier_curve_to`, …): the one seam between generators and backends. Implementations:
`path::SvgPath` (SVG path data, `path::svg(|p| …)`), `zink_figure::path::Bez` (a kurbo path for the
drawing list) and `zink_iced::IcedPath` (an iced canvas path).

*Curve.* How a line or area joins its points: `zink_d3::shape::Curve` (`Linear`, `Step`,
`StepAfter`, `Basis`, `BumpX`, `Cardinal { .. }`, `CatmullRom { .. }`, `MonotoneX`, `Natural`, and
their closed and open forms), d3’s curve factories as an enum.

*Recording.* `zink_series::Recording`: `f64` channels on one clock, held in chunks that appends never
move; `zink_series::Series` is a `Copy` view of one channel. It answers M4 thinning per pixel column
from an exact index that grows with every append.

== The figure level

*Figure.* `zink_figure::Figure`: a table of scales behind typed handles, panels in grid cells, a
layout, a title, legends, a locale and a theme. It is a description; resolving it fits the domains
and lays the grid out, and drawing it makes a drawing list.

*Panel.* `zink_figure::Panel`, one cell (or span of cells) of the figure's grid: its marks, axes,
title, legends in its corners, border, zoom handles and brush. `fig.panel(row, col)` makes or
returns it; `fig.panel_at(Cell::new(r, c).span(rows, cols))` spans tracks.

*Mark.* Something a panel draws from data: `zink_figure::mark::Mark`, implemented by `dots`,
`line`, `area`, `ribbon`, `bar_y`, `bar_x`, `rect`, `histogram`, `density_y`, `density_x`,
`image`, `note`, `rule_x`, `rule_y`, `span_x` and `span_y`. A mark of your own implements the trait
and draws through `mark::Ctx`.

*Axis.* At the d3 level `zink_d3::axis::Axis`, d3-axis: it draws its domain line and ticks into a
`PathContext` and returns its labels as positions and strings. At the figure level
`zink_figure::axis::Axis`, built from a handle (`axis::bottom(x).label("time [s]")`) and placed on
panels; the figure measures and draws its labels.

*Legend.* `zink_figure::legend::Legend`, built from an ordinal colour handle: one swatch and key per
entry. It goes into a figure `legend::Slot` beside the grid or a panel corner (`legend::Inset`).

*Colorbar.* `zink_figure::colorbar::Colorbar`, what a legend is to a continuous or binned colour
scale: a ramp labelled by the scale's own ticks, with optional end triangles (`colorbar::Extend`).
Legends and colorbars are both `legend::Guide`s.

*Layout.* How the figure's grid becomes rectangles: `zink_figure::layout::Grid` (track weights and
gaps in `layout::Length`, `px` or `em`). Each column takes the widest reach of its panels'
decorations (tick labels, axis labels, titles) past their plot areas; text is measured, not
estimated, and layout repeats until the labels fit.

*Theme.* `zink_figure::Theme`: colours, sizes and which lines are drawn, built as seaborn builds one
from a `theme::Style`, a `theme::Context`, a font scale and a palette of `theme::palette`, plus how
fitted domains end (`theme::Domains`).

*Handle.* `zink_figure::scale::ScaleRef<S>`, a typed, `Copy` reference to a scale in the figure's
table, returned by `fig.scale(s)` (domain as given) and `fig.fit(s)` (domain fitted to the data).
Marks, axes, legends, brushes and the widget's listeners all name scales by handle; two panels share
a scale by sharing a handle. A handle's type decides what it can do: an axis needs
`scale::Position`, a brush `scale::Invert`, a colorbar `colorbar::Ramp`. A handle carries its
figure: given to another figure it finds no scale (`Resolved::get_scale` is `None`), what uses it
draws nothing, and `fig.check` reports `check::Issue::ForeignHandle`.

*Drawing list.* `zink_list::List`: seven kinds of `zink_list::Command` (`Fill`, `Stroke`,
`Markers`, `Glyphs`, `Image`, and `Push` and `Pop`, which open and close a group with its transform
and clip) on kurbo geometry and peniko paints, a font table, and the parts that say which panel and
role drew each command. Every output renders this list.

*Output.* A backend that renders a drawing list: SVG (`zink_svg`), raster (`zink_raster`, by
vello_cpu, with PNG in `zink_raster::png`), PDF (`zink_pdf`, by krilla) and GIF
(`zink_figure::gif`). Before writing, a list is lowered (`zink_list::lower::lower`) to the commands
the backend draws natively (`lower::Caps`). Lowering draws a sweep gradient that a backend lacks
with the rasterizer it is given: `zink_raster::SWEEP`, or `None` where `zink_raster` is not at hand.

== The `Plot` widget

*The `Plot` widget.* `zink_iced::Plot`, an iced widget that shows a `Figure` as the pixels its PNG
would have, with a crosshair and a nearest-point highlight drawn over them, wheel zoom, drag pan,
brushing and live data.

*Listener.* A closure the `Plot` widget calls when a handle's domain changes:
`Plot::on_change(handle, f)` (the app then owns that domain), `Plot::on_brush(handle, f)` and
`Plot::on_hover(f)`.

*Gesture.* A wheel burst, a drag or a brush on the `Plot` widget: pointer input queued per frame,
applied through `zink_d3`'s `Zoom`, `BrushX` or `BrushY`, with the layout held still until the
gesture ends.

*Tile.* A 256 × 256 device-px square of a plot area, the unit the `Plot` widget renders, caches and
moves. A plot area has one grid of tiles, anchored at a data point so that a pan by whole device
pixels moves every tile unchanged, plus a ring of tiles around it rendered ahead of need.

*Preview.* An image the `Plot` widget shows while its sharp replacement renders: the previous tiles
mapped onto the new view by one affine map per axis, soft until the new tiles land.

*Cost model.* The `Plot` widget's prediction of a render's time: a fixed overhead per render plus a
time per pixel and per drawing item, seeded by two constants measured on a reference figure and
fitted to the widget's own renders on the machine it runs on, tiles apart from axis strips. It
decides which renders run inline on the UI thread.

*Render mode.* `zink_iced::plot::Render`: where changed cells render. `Auto` (inline while the cost
model says they fit half the frame budget, the rest on the pool), `Inline` or `Worker`.

*Caching.* `zink_iced::plot::Caching`: how the widget reuses rendered images. `On` (render again
only what changed), `Off` (every cell whenever any changed) or `Verify` (render kept images again
and compare, a diagnostic).

*Probe.* `zink_iced::plot::Probe`: a channel of `plot::probe::Sample`s describing what each frame of
a `Plot` cost and showed (UI stages, renders, previews), timed by a clock the app supplies. The
widget's tests read their frames through it.
