//! Spans: bands across the whole plot area between two values of one
//! scale, fitting that scale alone.

use zink_d3::color::Rgb;
use zink_d3::scale;
use zink_figure::mark::{span_x, span_y};
use zink_figure::scale::Fit;
use zink_figure::{Figure, Held, Target, Theme};
use zink_list::kurbo::{Rect, Shape, Size};
use zink_list::peniko::Brush;
use zink_list::{Command, List};
use zink_palette::COLORBLIND;

use super::{domains, draw, fitted, marked, near, solid};
use crate::figure::{cache, resolve};

/// The rectangles and paints a list's marks fill, in order.
fn filled(list: &List) -> Vec<(Rect, Brush)> {
    marked(list)
        .into_iter()
        .map(|c| {
            let Command::Fill { path, paint } = c else {
                panic!("not a fill: {c:?}");
            };
            (path.bounding_box(), paint.clone())
        })
        .collect()
}

/// Whether `a` and `b` agree within 1e-9 on every edge.
fn close(
    a: Rect,
    b: Rect,
) -> bool {
    let edges = |r: Rect| [r.x0, r.y0, r.x1, r.y1];
    near(&edges(a), &edges(b))
}

#[test]
fn a_span_runs_across_the_whole_plot_area_between_its_edges() {
    let mut fig = Figure::new();
    let x = fig.scale(scale::linear().domain([0.0, 10.0]));
    let y = fig.scale(scale::linear().domain([0.0, 10.0]));
    // A row with an edge at NaN and a row with no width draw nothing; the
    // edges of a row may come in either order.
    fig.panel(0, 0)
        .mark(span_x(
            [
                [2.0, 4.0],
                [f64::NAN, 1.0],
                [6.0, 6.0],
            ],
            x,
        ))
        .mark(span_y([[7.5, 5.0]], y));
    let area = resolve(&fig, &Held::default()).get_plot_areas()[0];
    let (w, h) = (area.width(), area.height());
    let rects: Vec<Rect> = filled(&draw(&fig))
        .into_iter()
        .map(|(r, _)| r)
        .collect();
    assert_eq!(rects.len(), 2, "{rects:?}");
    assert!(
        close(rects[0], Rect::new(0.2 * w, 0.0, 0.4 * w, h)),
        "{rects:?}"
    );
    assert!(
        close(rects[1], Rect::new(0.0, 0.25 * h, w, 0.5 * h)),
        "{rects:?}"
    );
}

#[test]
fn a_span_enters_the_fitting_of_its_own_scale_alone() {
    let alone = domains(|_, _, _| {});
    assert_eq!(alone, [[-0.05, 1.05], [-0.05, 1.05]]);
    // Its edges are fitted with the margin, so neither is held.
    let [x, y] = domains(|panel, x, _| {
        panel.mark(span_x([[-1.0, 3.0]], x));
    });
    assert!(near(&x, &[-1.2, 3.2]), "{x:?}");
    assert_eq!(y, alone[1]);
    let [x, y] = domains(|panel, _, y| {
        panel.mark(span_y([[-1.0, 3.0]], y));
    });
    assert_eq!(x, alone[0]);
    assert!(near(&y, &[-1.2, 3.2]), "{y:?}");
}

#[test]
fn a_span_alone_places_a_window_handle_across_its_plot_area() {
    // Without a mark placing it across, a window fits as `All`.
    let mut fig = Figure::new();
    let x = fig.fit_with(scale::linear(), Fit::Window(2.0));
    fig.panel(0, 0)
        .mark(span_x([[0.0, 10.0]], x));
    let [left, right] = resolve(&fig, &Held::default())
        .get_scale(x)
        .expect("a handle of fig")
        .get_domain();
    assert!(
        near(&[right - left], &[2.0]) && right >= 10.0,
        "{left}, {right}"
    );
}

#[test]
fn a_span_covers_the_overscan_a_widget_holds() {
    let mut fig = Figure::new();
    let x = fig.scale(scale::linear().domain([0.0, 10.0]));
    fig.panel(0, 0)
        .mark(span_x([[2.0, 4.0]], x));
    let mut held = Held::default();
    held.overscan(10.0);
    let size = Size::new(640.0, 480.0);
    let list = fig.draw_with(&mut cache(), size, Target::Vector, &held);
    let h = resolve(&fig, &held).get_plot_areas()[0].height();
    let (r, _) = filled(&list)[0];
    assert!(near(&[r.y0, r.y1], &[-10.0, h + 10.0]), "{r:?}");
}

#[test]
fn a_span_takes_a_palette_or_a_fixed_color() {
    let (mut fig, x, y) = fitted();
    let color = fig.scale(scale::ordinal(["a", "b"], COLORBLIND));
    let tint = Rgb::hex(0xeeeeee);
    fig.panel(0, 0)
        .mark(span_x([[0.0, 1.0]], x))
        .mark(span_x([[1.0, 2.0]], x).fill(color, "b"))
        .mark(span_y([[0.0, 1.0]], y).fill_color(tint))
        .mark(span_y([[1.0, 2.0]], y).fill(color, "z"));
    let paints: Vec<Brush> = filled(&draw(&fig))
        .into_iter()
        .map(|(_, p)| p)
        .collect();
    let gray = Theme::default().get_gray();
    let expected = [
        COLORBLIND[0],
        COLORBLIND[1],
        tint,
        gray,
    ]
    .map(solid);
    assert_eq!(paints, expected);
}

#[test]
fn a_span_takes_an_opacity() {
    let (mut fig, x, _) = fitted();
    let half = Rgb::hex(0x336699).with_opacity(0.5);
    fig.panel(0, 0)
        .mark(
            span_x([[0.0, 1.0]], x)
                .opacity(0.4)
                .opacity(f64::NAN),
        )
        .mark(
            span_x([[1.0, 2.0]], x)
                .fill_color(half)
                .opacity(0.5),
        )
        .mark(span_x([[2.0, 3.0]], x).opacity(2.0));
    let paints: Vec<Brush> = filled(&draw(&fig))
        .into_iter()
        .map(|(_, p)| p)
        .collect();
    let expected = [
        COLORBLIND[0].with_opacity(0.4),
        half.with_opacity(0.25),
        COLORBLIND[0],
    ];
    assert_eq!(paints, expected.map(solid));
}

#[cfg(feature = "fonts")]
#[test]
fn a_span_key_outside_the_palette_is_reported() {
    use zink_figure::check::Issue;

    let (mut fig, x, _) = fitted();
    let color = fig.scale(scale::ordinal(["a", "b"], COLORBLIND));
    fig.panel(0, 0)
        .mark(span_x([[0.0, 1.0]], x).fill(color, "a"))
        .mark(span_x([[1.0, 2.0]], x).fill(color, "z"));
    let issues = fig.check(Size::new(640.0, 480.0));
    assert_eq!(issues, [Issue::UnknownKey { panel: 0, mark: 1 }]);
}

#[cfg(feature = "fonts")]
#[test]
fn a_span_edge_outside_a_band_domain_is_reported() {
    use zink_figure::check::Issue;

    let mut fig = Figure::new();
    let band = fig.scale(scale::band(["a", "b", "c"]));
    fig.panel(0, 0)
        .mark(span_x([["a", "c"], ["a", "z"]], band));
    let issues = fig.check(Size::new(640.0, 480.0));
    let one = Issue::OutsideDomain {
        handle: band.get_index(),
        count: 1,
    };
    assert_eq!(issues, [one]);
}
