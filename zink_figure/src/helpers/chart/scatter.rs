//! [`Scatter`]: a scatter plot.

use zink_d3::scale;
use zink_series::{Data, Points};

use crate::helpers::chart::setup::Setup;
use crate::{Figure, mark};

/// A scatter plot: dots on fitted linear x and y scales (see [`scatter`]).
pub struct Scatter<'a> {
    points: Points<'a, f64, f64>,
    setup: Setup,
}

impl<'a> std::fmt::Debug for Scatter<'a> {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        f.debug_struct("Scatter")
            .finish_non_exhaustive()
    }
}

/// A scatter plot of `points`: one [`mark::dots`] in the theme palette's
/// first color at the theme's marker size on linear x and y scales fitted
/// to them, with a bottom and a left axis with minor ticks. It has one
/// series and so no legend. For sized and colored dots with legends, use
/// [`dots`](mark::dots)' `size_by` and `fill_by` with
/// [`helpers::legend`](crate::helpers::legend) on a figure of your own.
///
/// ```
/// use zink_figure::helpers::chart;
///
/// let points = (0..40).map(|i| {
///     let t = f64::from(i);
///     (t, (t * 0.4).sin() + 0.05 * t)
/// });
/// let fig = chart::scatter(points).x_label("t").y_label("signal").figure();
/// ```
pub fn scatter<'a>(points: impl IntoIterator<Item = (f64, f64)>) -> Scatter<'a> {
    Scatter {
        points: points.into_points(),
        setup: Setup::default(),
    }
}

impl<'a> Scatter<'a> {
    /// The figure: one panel with the dots, its axes and title.
    #[must_use]
    pub fn figure(self) -> Figure<'a> {
        let Scatter { points, setup } = self;
        let mut fig = setup.figure();
        let (x, y) = (fig.fit(scale::linear()), fig.fit(scale::linear()));
        let panel = fig.panel(0, 0);
        panel.mark(mark::dots(points, x, y));
        setup.axes(panel, x, y);
        fig
    }
}

finish!(impl['a] Scatter<'a>);
