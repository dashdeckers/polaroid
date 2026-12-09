//! Hit testing: the points marks draw, found by position.

use zink_d3::jiff::Timestamp;
use zink_d3::scale::{self, Linear};
use zink_d3::time;
use zink_figure::hit::{Reading, Readout};
use zink_figure::mark::{
    Bins,
    Grid,
    area,
    bar_x,
    bar_y,
    bar_y_spans,
    density_y,
    dots,
    histogram,
    image,
    line,
    rect,
    ribbon,
    rule_y,
};
use zink_figure::scale::ScaleRef;
use zink_figure::{Figure, Held, Target, axis};
use zink_list::kurbo::{Point, Size};
use zink_palette::COLORBLIND;
use zink_text::Text;

use crate::figure::cache;
use crate::trace;

/// A one-panel figure whose scales map values to figure px at 640 × 480
/// (the plot area fills the padded canvas: no axes), and its handles.
fn identity() -> (Figure<'static>, ScaleRef<Linear>, ScaleRef<Linear>) {
    let pad = 0.8 * 44.0 / 3.0;
    let mut fig = Figure::new();
    let x = fig.scale(scale::linear().domain([pad, 640.0 - pad]));
    let y = fig.scale(scale::linear().domain([480.0 - pad, pad]));
    fig.panel(0, 0);
    (fig, x, y)
}

#[test]
fn the_nearest_dot_within_the_radius_is_found_with_its_index() {
    let (mut fig, x, y) = identity();
    fig.panel(0, 0)
        .mark(dots(
            [
                (10.0, 10.0),
                (20.0, 10.0),
                (200.0, 200.0),
            ],
            x,
            y,
        ))
        .mark(rule_y(100.0, y));
    let mut cache = cache();
    let size = Size::new(640.0, 480.0);
    let r = fig.resolve(size, &mut cache, &Held::default(), Target::Vector);
    let index = fig.hits(&r, &mut cache);
    assert_eq!(index.len(), 3, "rules report none");
    let hit = index
        .nearest(Point::new(12.0, 11.0), 5.0)
        .expect("a dot");
    assert_eq!((hit.panel, hit.mark, hit.index), (0, 0, 0));
    assert!((hit.distance - 5.0_f64.sqrt()).abs() < 1e-9, "{hit:?}");
    assert!((hit.at - Point::new(10.0, 10.0)).hypot() < 1e-9, "{hit:?}");
    assert_eq!(index.nearest(Point::new(100.0, 100.0), 5.0), None);
}

#[test]
fn equally_near_points_go_to_the_first_reported() {
    let (mut fig, x, y) = identity();
    fig.panel(0, 0)
        .mark(dots([(50.0, 50.0)], x, y))
        .mark(dots([(30.0, 30.0), (50.0, 50.0)], x, y));
    let mut cache = cache();
    let size = Size::new(640.0, 480.0);
    let r = fig.resolve(size, &mut cache, &Held::default(), Target::Vector);
    let hit = fig
        .hits(&r, &mut cache)
        .nearest(Point::new(51.0, 50.0), 2.0)
        .expect("a dot");
    assert_eq!((hit.mark, hit.index), (0, 0));
}

#[test]
fn lines_report_their_points_and_thinned_ones_their_kept_samples_without_a_query() {
    let (mut fig, x, y) = identity();
    fig.panel(0, 0)
        .mark(line(
            [
                (100.0, 100.0),
                (300.0, 200.0),
                (900.0, 300.0),
            ],
            x,
            y,
        ));
    let mut cache = cache();
    let size = Size::new(640.0, 480.0);
    let r = fig.resolve(size, &mut cache, &Held::default(), Target::Vector);
    let index = fig.hits(&r, &mut cache);
    // The third point lies outside the plot area.
    assert_eq!(index.len(), 2);
    let hit = index
        .nearest(Point::new(299.0, 201.0), 3.0)
        .expect("a vertex");
    assert_eq!(hit.index, 1);

    let rec = trace::recording(100_000);
    let fig = trace::trace(&rec);
    let mut cache = crate::figure::cache();
    let target = Target::Screen { scale: 1.0 };
    let held = Held::default();
    fig.draw_with(&mut cache, trace::SIZE, target, &held);
    let queries = cache
        .get_stats()
        .m4_queries;
    let r = fig.resolve(trace::SIZE, &mut cache, &held, target);
    let index = fig.hits(&r, &mut cache);
    assert_eq!(
        cache
            .get_stats()
            .m4_queries,
        queries,
        "read from the memo"
    );
    // M4 keeps at most four samples per column of each line's panel.
    let columns: f64 = r
        .get_plot_areas()
        .iter()
        .map(|a| a.width())
        .sum();
    assert!(index.len() > 1000 && (index.len() as f64) <= 3.0 * 4.0 * columns + 12.0);
}

/// The hit index of `fig` resolved at 640 × 480 for vector output.
fn indexed(fig: &Figure<'_>) -> zink_figure::hit::Index {
    let mut cache = cache();
    let size = Size::new(640.0, 480.0);
    let r = fig.resolve(size, &mut cache, &Held::default(), Target::Vector);
    fig.hits(&r, &mut cache)
}

#[test]
fn bars_are_found_at_the_centre_of_their_value_end() {
    let (mut fig, x, y) = identity();
    fig.panel(0, 0)
        .mark(bar_y(
            [
                (100.0, 200.0),
                (300.0, 150.0),
                (400.0, 1000.0),
            ],
            x,
            y,
        ))
        .mark(bar_x([(400.0, 50.0)], x, y))
        .mark(bar_y_spans([(500.0, [300.0, 100.0])], x, y));
    let index = indexed(&fig);
    assert_eq!(index.len(), 4, "the third bar ends outside the plot area");
    for (at, mark, i) in [
        (Point::new(100.0, 200.0), 0, 0),
        (Point::new(300.0, 150.0), 0, 1),
        (Point::new(400.0, 50.0), 1, 0),
        (Point::new(500.0, 100.0), 2, 0),
    ] {
        let hit = index
            .nearest(at, 1.0)
            .expect("a bar");
        assert_eq!((hit.mark, hit.index), (mark, i), "{at:?}");
        assert!((hit.at - at).hypot() < 1e-9, "{hit:?}");
    }
}

#[test]
fn histogram_bars_are_found_at_the_centre_of_their_top_dodged_or_binned() {
    let mut fig = Figure::new();
    let keys = fig.scale(scale::band(["a", "b"]));
    let numbers = fig.scale(scale::linear().domain([0.0, 4.0]));
    let count = fig.scale(scale::linear().domain([0.0, 4.0]));
    let color = fig.scale(scale::ordinal(["p", "q"], COLORBLIND));
    fig.panel(0, 0)
        .mark(
            histogram(["b", "a", "b"], keys, count)
                .fill(color, "q")
                .dodge(),
        );
    fig.panel(1, 0)
        .mark(histogram([0.5, 1.5, 1.5], numbers, count).bins(Bins::Count(2)));
    let mut cache = cache();
    let size = Size::new(640.0, 480.0);
    let r = fig.resolve(size, &mut cache, &Held::default(), Target::Vector);
    let index = fig.hits(&r, &mut cache);
    assert_eq!(index.len(), 4);
    let [top, bottom] = [
        r.get_plot_areas()[0],
        r.get_plot_areas()[1],
    ];
    let place = |area: zink_list::kurbo::Rect, x: f64, y: f64| {
        Point::new(area.x0 + x * area.width(), area.y0 + y * area.height())
    };
    for (at, panel, i) in [
        (place(top, 7.0 / 8.0, 0.5), 0, 0),
        (place(top, 3.0 / 8.0, 0.75), 0, 1),
        (place(bottom, 0.75 / 4.0, 0.75), 1, 0),
        (place(bottom, 1.25 / 4.0, 0.5), 1, 1),
    ] {
        let hit = index
            .nearest(at, 1.0)
            .expect("a bar");
        assert_eq!((hit.panel, hit.mark, hit.index), (panel, 0, i), "{at:?}");
        assert!((hit.at - at).hypot() < 1e-9, "{hit:?} against {at:?}");
    }
}

#[test]
fn densities_unsaid_rects_and_unsaid_images_report_no_hits() {
    let (mut fig, x, y) = identity();
    let heat = fig.scale(scale::sequential([0.0, 1.0], zink_palette::viridis));
    let grid = Grid::new(1, 1, vec![0.5]).expect("one value");
    fig.panel(0, 0)
        .mark(density_y([100.0, 150.0, 200.0, 260.0], y, x))
        .mark(rect([([100.0, 200.0], [100.0, 200.0])], x, y))
        .mark(image(
            grid.extent([100.0, 300.0], [100.0, 300.0]),
            x,
            y,
            heat,
        ));
    let index = indexed(&fig);
    assert!(index.is_empty(), "{} points", index.len());
}

#[test]
fn a_readout_gives_each_lines_value_label_and_color_at_the_pointers_x() {
    let (mut fig, x, y) = identity();
    let keys = fig.scale(scale::ordinal(["FL  12", "RR 340"], COLORBLIND));
    fig.panel(0, 0)
        .mark(line([(100.0, 100.0), (300.0, 300.0)], x, y).stroke(keys, "FL  12"))
        .mark(dots([(150.0, 50.0)], x, y))
        .mark(line([(200.0, 50.0), (400.0, 250.0)], x, y).stroke(keys, "RR 340"))
        .mark(line([(120.0, 400.0), (180.0, 400.0)], x, y));
    let mut cache = cache();
    let size = Size::new(640.0, 480.0);
    let r = fig.resolve(size, &mut cache, &Held::default(), Target::Vector);
    let index = fig.hits(&r, &mut cache);
    // x = 250: both keyed lines span it, the short line does not, dots
    // are not curves. Data is figure px on these scales.
    let read = index
        .read(Point::new(250.0, 240.0))
        .expect("inside the plot area");
    assert_eq!(read.panel, 0);
    let marks: Vec<usize> = read
        .readings
        .iter()
        .map(|r| r.mark)
        .collect();
    assert_eq!(marks, [0, 2]);
    let [fl, rr] = [
        &read.readings[0],
        &read.readings[1],
    ];
    assert_eq!(fl.label.as_deref(), Some("FL  12"));
    assert_eq!(rr.label.as_deref(), Some("RR 340"));
    assert_eq!((fl.color, rr.color), (COLORBLIND[0], COLORBLIND[1]));
    let data = |r: &zink_figure::hit::Reading| {
        r.data
            .map(|d| d.map(|v| (v * 1e6).round() / 1e6))
    };
    assert_eq!(data(fl), Some([250.0, 250.0]));
    assert_eq!(data(rr), Some([250.0, 100.0]));
    assert!(
        (fl.at.x - 250.0).abs() < 1e-9 && (fl.at.y - 250.0).abs() < 1e-9,
        "{fl:?}"
    );
    // An unkeyed line reads without a label, in the palette's first color.
    let read = index
        .read(Point::new(150.0, 100.0))
        .expect("inside");
    let short = read
        .readings
        .iter()
        .find(|r| r.mark == 3)
        .expect("the short line");
    assert_eq!(short.label, None);
    assert_eq!(
        index.read(Point::new(1.0, 1.0)),
        None,
        "outside the plot area"
    );
}

/// `words` as owned pairs.
fn said(words: &[(&str, &str)]) -> Vec<(String, String)> {
    words
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

#[test]
fn marks_say_their_words_and_rects_that_say_some_are_found_at_their_middle() {
    let (mut fig, x, y) = identity();
    let names = ["pump", "fan"];
    fig.panel(0, 0)
        .mark(
            dots([(10.0, 10.0), (20.0, 10.0)], x, y)
                .tip(move |i| vec![("machine".into(), names[i].into())]),
        )
        .mark(
            line([(100.0, 100.0), (200.0, 100.0)], x, y)
                .tip(|i| vec![("sample".into(), i.to_string())]),
        )
        .mark(
            rect([([300.0, 340.0], [300.0, 320.0])], x, y)
                .tip(|_| vec![("cell".into(), "hot".into())]),
        )
        .mark(rect([([400.0, 440.0], [300.0, 320.0])], x, y));
    let index = indexed(&fig);
    assert_eq!(index.len(), 5, "two dots, two vertices, one rect");
    let hit = index
        .nearest(Point::new(321.0, 310.0), 2.0)
        .expect("the middle of the rect that says something");
    assert_eq!((hit.mark, hit.index), (2, 0));
    assert_eq!(
        fig.tip(hit.panel, hit.mark, hit.index),
        said(&[("cell", "hot")])
    );
    assert_eq!(fig.tip(0, 0, 1), said(&[("machine", "fan")]));
    assert_eq!(fig.tip(0, 1, 1), said(&[("sample", "1")]));
    assert!(
        fig.tip(0, 3, 0)
            .is_empty(),
        "a rect that says nothing"
    );
    assert!(
        fig.tip(0, 9, 0)
            .is_empty()
            && fig
                .tip(4, 0, 0)
                .is_empty()
    );
}

/// `fig` resolved at 640 × 480 for vector output, read at `(sx, sy)` of
/// its first plot area's width and height.
fn read_at(
    fig: &Figure<'_>,
    (sx, sy): (f64, f64),
) -> Readout {
    let mut cache = cache();
    let size = Size::new(640.0, 480.0);
    let r = fig.resolve(size, &mut cache, &Held::default(), Target::Vector);
    let index = fig.hits(&r, &mut cache);
    let area = r.get_plot_areas()[0];
    let at = Point::new(area.x0 + sx * area.width(), area.y0 + sy * area.height());
    fig.read(&r, &index, at)
        .expect("inside the plot area")
}

#[test]
fn a_readout_names_and_writes_its_x_and_every_line_area_and_bar_as_their_axes_do() {
    let mut fig = Figure::new();
    let x = fig.scale(scale::linear().domain([0.0, 10.0]));
    let y = fig.scale(scale::linear().domain([0.0, 100.0]));
    fig.panel(0, 0)
        .mark(line([(0.0, 0.0), (10.0, 100.0)], x, y))
        .mark(area([(0.0, 20.0), (10.0, 20.0)], x, y))
        .mark(bar_y([(5.0, 70.0)], x, y).width(40.0))
        .axis(axis::bottom(x).label("speed [km/h]"))
        .axis(axis::left(y).label(Text::from("level ").push(zink_text::typst("$m$"))));
    let read = read_at(&fig, (0.5, 0.5));
    assert_eq!(
        read.label
            .as_deref(),
        Some("speed [km/h]")
    );
    assert_eq!(read.text.as_deref(), Some("5"));
    let written: Vec<(Option<&str>, Option<&str>)> = read
        .readings
        .iter()
        .map(|r| (r.label.as_deref(), r.text.as_deref()))
        .collect();
    let level = Some("level $m$");
    assert_eq!(
        written,
        [
            (level, Some("50")),
            (level, Some("20")),
            (level, Some("70"))
        ]
    );
    // Past the bar's width only the line and the area read.
    let read = read_at(&fig, (0.9, 0.5));
    let marks: Vec<usize> = read
        .readings
        .iter()
        .map(|r| r.mark)
        .collect();
    assert_eq!(marks, [0, 1]);
}

#[test]
fn a_readout_writes_instants_bands_and_log_values_as_their_axes_do() {
    let day: [Timestamp; 2] = [
        "2026-01-01T00:00:00Z"
            .parse()
            .expect("an instant"),
        "2026-01-02T00:00:00Z"
            .parse()
            .expect("an instant"),
    ];
    let mut fig = Figure::new();
    let t = fig.scale(time::utc().domain(day));
    let level = fig.scale(scale::log().domain([1.0, 1000.0]));
    fig.panel(0, 0)
        .mark(line(
            [
                (day[0], 1.0),
                (day[1], 1000.0),
            ],
            t,
            level,
        ))
        .axis(axis::bottom(t))
        .axis(axis::left(level));
    // 12:28:48 is written to its minute, a pixel being some two minutes,
    // not at the hour of the ticks around it; the line's 10^1.56 as a log
    // tick, though the axis leaves such a tick unlabeled.
    let read = read_at(&fig, (0.52, 0.5));
    assert_eq!(read.text.as_deref(), Some("12:29"));
    assert_eq!(read.label, None, "an axis without a title");
    let reading = &read.readings[0];
    assert_eq!(reading.data, None, "instants are not numbers");
    assert_eq!(
        reading
            .text
            .as_deref(),
        Some("36.3078")
    );

    // Ten minutes over the plot area: a pixel is about a second.
    let minutes: [Timestamp; 2] = [
        day[0],
        "2026-01-01T00:10:00Z"
            .parse()
            .expect("an instant"),
    ];
    let mut fig = Figure::new();
    let t = fig.scale(time::utc().domain(minutes));
    let v = fig.scale(scale::linear().domain([0.0, 3.0]));
    fig.panel(0, 0)
        .mark(line(
            [
                (minutes[0], 1.0),
                (minutes[1], 2.0),
            ],
            t,
            v,
        ))
        .axis(axis::bottom(t));
    let read = read_at(&fig, (0.52, 0.5));
    assert_eq!(read.text.as_deref(), Some("00:05:12"));

    let mut fig = Figure::new();
    let keys = fig.scale(scale::band(["a", "b"]));
    let count = fig.scale(scale::linear().domain([0.0, 10.0]));
    fig.panel(0, 0)
        .mark(bar_y([("a", 3.0), ("b", 7.0)], keys, count))
        .axis(axis::bottom(keys))
        .axis(axis::left(count).label("count"));
    let read = read_at(&fig, (0.75, 0.5));
    assert_eq!(read.text, None, "a band has no inverse");
    let [bar] = &read.readings[..] else {
        panic!("one bar spans the x: {read:?}");
    };
    assert_eq!(
        (bar.label.as_deref(), bar.text.as_deref()),
        (Some("count"), Some("7"))
    );
}

/// `fig` resolved at 640 × 480 for vector output, read at `at`.
fn read_px(
    fig: &Figure<'_>,
    at: Point,
) -> Readout {
    let mut cache = cache();
    let size = Size::new(640.0, 480.0);
    let r = fig.resolve(size, &mut cache, &Held::default(), Target::Vector);
    let index = fig.hits(&r, &mut cache);
    fig.read(&r, &index, at)
        .expect("inside the plot area")
}

#[test]
fn a_readout_reads_horizontal_bars_ribbon_edges_areas_and_cells_with_their_words() {
    let (mut fig, x, y) = identity();
    let heat = fig.scale(scale::sequential([0.0, 1.0], zink_palette::viridis));
    let values = [0.1, 0.2, 0.3, 0.4];
    // Two by two cells over x 400 to 600, row 0 from y 300 to 200.
    let cells = Grid::new(2, 2, values.to_vec())
        .expect("four values")
        .extent([400.0, 600.0], [300.0, 100.0]);
    let words = |name: &'static str| move |i: usize| vec![(name.to_owned(), i.to_string())];
    fig.panel(0, 0)
        .mark(bar_x([(300.0, 50.0), (200.0, 80.0)], x, y).tip(words("bar")))
        .mark(
            ribbon(
                [
                    (100.0, 100.0, 200.0),
                    (200.0, 150.0, 250.0),
                ],
                x,
                y,
            )
            .tip(words("row")),
        )
        .mark(area([(100.0, 400.0), (300.0, 400.0)], x, y).tip(words("point")))
        .mark(image(cells, x, y, heat).tip(move |i| vec![("value".into(), values[i].to_string())]));
    let read = |x: f64, y: f64| read_px(&fig, Point::new(x, y)).readings;
    let items = |got: &[Reading]| -> Vec<(usize, usize)> {
        got.iter()
            .map(|r| (r.mark, r.index))
            .collect()
    };
    let near = |r: &Reading, x: f64, y: f64| (r.at - Point::new(x, y)).hypot() < 1e-9;
    // The first horizontal bar spans y 38 to 62 (0.8 of the keys' gap), and
    // the area's second point is the nearer.
    let got = read(250.0, 55.0);
    assert_eq!(items(&got), [(0, 0), (2, 1)]);
    assert!(near(&got[0], 300.0, 55.0), "{got:?}");
    assert_eq!(got[0].tip, said(&[("bar", "0")]));
    assert_eq!(got[1].tip, said(&[("point", "1")]));
    // Both edges of the ribbon, lower first, halfway between its rows.
    let got = read(150.0, 300.0);
    assert_eq!(items(&got), [(1, 0), (1, 0), (2, 0)]);
    assert!(near(&got[0], 150.0, 125.0) && near(&got[1], 150.0, 225.0));
    assert_eq!(got[1].tip, said(&[("row", "0")]));
    // The cell holding the position: row 1, column 1.
    let got = read(550.0, 150.0);
    assert_eq!(items(&got), [(3, 3)]);
    assert!(near(&got[0], 550.0, 150.0), "{got:?}");
    assert_eq!(got[0].tip, said(&[("value", "0.4")]));
    // Cells and ribbon edges are hit as well.
    let index = indexed(&fig);
    let hit = index
        .nearest(Point::new(452.0, 248.0), 4.0)
        .expect("a cell's middle");
    assert_eq!((hit.mark, hit.index), (3, 0));
    let hit = index
        .nearest(Point::new(201.0, 249.0), 2.0)
        .expect("an upper edge");
    assert_eq!((hit.mark, hit.index), (1, 1));
}

#[test]
fn a_readout_writes_a_horizontal_bars_value_by_its_horizontal_axis() {
    let mut fig = Figure::new();
    let load = fig.scale(scale::linear().domain([0.0, 10.0]));
    let keys = fig.scale(scale::band(["a", "b"]));
    fig.panel(0, 0)
        .mark(bar_x([(4.0, "a"), (7.0, "b")], load, keys))
        .axis(axis::bottom(load).label("load"))
        .axis(axis::left(keys));
    // Band "a" is the lower half.
    let read = read_at(&fig, (0.2, 0.75));
    let [bar] = &read.readings[..] else {
        panic!("one bar spans the y: {read:?}");
    };
    assert_eq!(
        (bar.label.as_deref(), bar.text.as_deref()),
        (Some("load"), Some("4"))
    );
}

#[test]
fn a_histogram_says_each_bar_from_its_ends_and_count() {
    let mut fig = Figure::new();
    let x = fig.scale(scale::linear().domain([0.0, 4.0]));
    let count = fig.scale(scale::linear().domain([0.0, 4.0]));
    fig.panel(0, 0)
        .mark(
            histogram([0.5, 1.5, 1.5], x, count)
                .bins(Bins::Count(2))
                .tip(|[a, b], n| vec![(format!("{a}..{b}"), n.to_string())]),
        );
    let read = read_at(&fig, (0.3, 0.5));
    assert_eq!(read.readings[0].tip, said(&[("1..1.5", "2")]));
    assert_eq!(fig.tip(0, 0, 0), said(&[("0.5..1", "1")]));
}

#[test]
fn a_readout_of_another_figures_layout_is_not_written() {
    let mut fig = Figure::new();
    let x = fig.scale(scale::linear().domain([0.0, 10.0]));
    let y = fig.scale(scale::linear().domain([0.0, 10.0]));
    fig.panel(0, 0)
        .mark(line([(0.0, 0.0), (10.0, 10.0)], x, y))
        .axis(axis::bottom(x).label("x"));
    let mut cache = cache();
    let size = Size::new(640.0, 480.0);
    let r = fig.resolve(size, &mut cache, &Held::default(), Target::Vector);
    let index = fig.hits(&r, &mut cache);
    let at = r.get_plot_areas()[0].center();
    let other = Figure::new();
    let read = other
        .read(&r, &index, at)
        .expect("the index still reads");
    assert_eq!((read.label, read.text), (None, None));
    assert_eq!(read.readings.len(), 1);
}

#[test]
fn the_index_lists_every_point_in_the_order_reported_each_as_found_at_its_own_place() {
    let (mut fig, x, y) = identity();
    fig.panel(0, 0)
        .mark(dots([(10.0, 10.0), (20.0, 10.0)], x, y))
        .mark(line([(100.0, 100.0), (200.0, 100.0)], x, y));
    let index = indexed(&fig);
    let listed: Vec<(usize, usize)> = index
        .points()
        .map(|hit| (hit.mark, hit.index))
        .collect();
    assert_eq!(listed, [(0, 0), (0, 1), (1, 0), (1, 1)]);
    for hit in index.points() {
        assert_eq!(index.nearest(hit.at, 0.0), Some(hit));
    }
}
