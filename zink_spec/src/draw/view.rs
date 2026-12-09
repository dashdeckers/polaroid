//! The view of a figure: each axis of numbers held at a part of what the whole figure gives it.

use zink_figure::cache::Cache;
use zink_figure::{Held, Target};
use zink_list::kurbo::Size;

use super::Drawn;
use crate::spec::View;

/// Returns the scales `view` holds: each of the figure's axes over its part of the whole's.
pub(super) fn held(
    view: &View,
    (figure, axes): &Drawn,
    size: Size,
    cache: &mut Cache,
) -> Held {
    let mut held = Held::default();
    if *view == View::default() {
        return held;
    }
    // the whole figure is fitted first: a part is told along what its data gives each axis
    let whole = figure.resolve(size, cache, &Held::default(), Target::Vector);
    for (part, axes) in [view.x, view.y]
        .into_iter()
        .zip(axes)
    {
        for (axis, scale) in axes
            .iter()
            .filter_map(|axis| Some((*axis, whole.get_scale(*axis)?)))
        {
            let along = scale
                .clone()
                .range([0.0, 1.0]);
            if let Some(part) = part {
                let ends = part.map(|place| along.invert(place));
                held.hold(
                    axis,
                    scale
                        .clone()
                        .domain(ends),
                );
            }
        }
    }
    held
}
