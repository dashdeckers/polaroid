//! [`Sink`]: where a mark reports the points it draws.

use kurbo::{Point, Rect, Vec2};
use zink_d3::color::Rgb;

use crate::scale::{Kind, ScaleRef};

/// A point a mark reported, in figure px.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Reported {
    /// The datum's index.
    pub(crate) index: usize,
    /// Where it is drawn.
    pub(crate) at: Point,
    /// Its x and y in its scales' domains, when both are numbers.
    pub(crate) data: Option<[f64; 2]>,
    /// The positions it stands for, when it stands for a region (a bar, a
    /// cell); unbounded along the sides the region spans whole.
    pub(crate) within: Option<Rect>,
}

/// What a curve is: its legend label, its color and its y handle.
#[derive(Debug, Clone)]
pub(crate) struct Series {
    pub(crate) label: Option<String>,
    pub(crate) color: Rgb,
    /// Its y handle, whose axis writes its values.
    pub(crate) y: Option<ScaleRef<()>>,
}

/// Where a mark reports the points it draws, for hit testing: each datum's
/// index and where it is drawn, in the panel's coordinates (the plot area
/// spans `[0, w] × [0, h]`, as when drawing). A mark that is a curve also
/// says what it is ([`series`](Sink::series)), which handle its values are
/// on ([`values_on`](Sink::values_on)) and where its points lie in data
/// ([`push_data`](Sink::push_data)), so a readout gives its value at any x
/// ([`Index::read`](crate::hit::Index::read)). A bar stands for a span of x
/// ([`push_across`](Sink::push_across)) and a cell for a region
/// ([`push_within`](Sink::push_within)), where a readout reads it.
#[derive(Debug)]
pub struct Sink {
    origin: Vec2,
    points: Vec<Reported>,
    /// Each curve, with the index in `points` of its first point.
    series: Vec<(Series, usize)>,
    y: Option<ScaleRef<()>>,
}

impl Sink {
    /// A sink for a panel whose plot area starts at `origin`, figure px.
    pub(crate) fn new(origin: Point) -> Sink {
        Sink {
            origin: origin.to_vec2(),
            points: Vec::new(),
            series: Vec::new(),
            y: None,
        }
    }

    /// Reports datum `index` drawn at `at`, in the panel's coordinates.
    pub fn push(
        &mut self,
        index: usize,
        at: Point,
    ) {
        self.report(index, at, None, None);
    }

    /// Reports datum `index` drawn at `at`, in the panel's coordinates,
    /// whose x and y are `data` in its scales' domains.
    pub fn push_data(
        &mut self,
        index: usize,
        at: Point,
        data: [f64; 2],
    ) {
        self.report(index, at, Some(data), None);
    }

    /// Reports datum `index` drawn at `at`, in the panel's coordinates, as
    /// standing for x from `across[0]` to `across[1]` px: a readout at any
    /// x there reads it, as a bar is read anywhere across its width.
    pub fn push_across(
        &mut self,
        index: usize,
        at: Point,
        across: [f64; 2],
    ) {
        let [a, b] = across;
        let within = Rect::new(a, f64::NEG_INFINITY, b, f64::INFINITY);
        self.push_within(index, at, within);
    }

    /// Reports datum `index` drawn at `at`, in the panel's coordinates, as
    /// standing for every position in `within`: a readout there reads it,
    /// as a horizontal bar is read anywhere along its height (`within`
    /// unbounded across x) and an image's cell anywhere in it.
    pub fn push_within(
        &mut self,
        index: usize,
        at: Point,
        within: Rect,
    ) {
        let within = within.abs() + self.origin;
        self.report(index, at, None, Some(within));
    }

    /// Says the mark is a curve a readout reads at any x: its legend label,
    /// if it has one, and the color it is drawn in. Said again, the points
    /// reported after it are another curve of the mark, as a ribbon's
    /// upper edge is after its lower one.
    pub fn series(
        &mut self,
        label: Option<String>,
        color: Rgb,
    ) {
        let series = Series {
            label,
            color,
            y: None,
        };
        self.series
            .push((series, self.points.len()));
    }

    /// Says the curve's values are on `y`, so a readout writes them as an
    /// axis of `y` writes its ticks, and names an unlabeled curve by that
    /// axis's title. A curve whose values run across the plot area (a
    /// horizontal bar's) is on an x handle.
    pub fn values_on<S: Kind>(
        &mut self,
        y: ScaleRef<S>,
    ) {
        self.y = Some(y.erased());
    }

    /// The points reported, in figure px, in order, and each curve with
    /// its points' range among them.
    pub(crate) fn into_parts(self) -> (Vec<Reported>, Vec<(Series, std::ops::Range<usize>)>) {
        let y = self.y;
        let ends = self
            .series
            .iter()
            .skip(1)
            .map(|(_, start)| *start);
        let ends: Vec<usize> = ends
            .chain([self.points.len()])
            .collect();
        let series = self
            .series
            .into_iter()
            .zip(ends)
            .map(|((series, start), end)| (Series { y, ..series }, start..end))
            .collect();
        (self.points, series)
    }

    /// Reports a point, moved to figure px.
    fn report(
        &mut self,
        index: usize,
        at: Point,
        data: Option<[f64; 2]>,
        within: Option<Rect>,
    ) {
        self.points
            .push(Reported {
                index,
                at: at + self.origin,
                data,
                within,
            });
    }
}
