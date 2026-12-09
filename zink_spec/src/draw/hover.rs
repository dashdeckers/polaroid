//! What a picture says under the cursor: where its panels and its points are, as JSON.

use std::collections::HashSet;

use serde::Serialize;
use zink_figure::cache::Cache;
use zink_figure::{Figure, Held, Target};
use zink_list::kurbo::Size;

/// The plot area of each panel as its left, top, right and bottom, and each point with what it
/// says; every place runs from 0 to 1 along the width and the height of the picture.
#[derive(Serialize)]
struct Hover {
    areas: Vec<[f32; 4]>,
    points: Vec<(f32, f32, String)>,
}

/// Returns the JSON of the panels of `figure` as `held` draws it, and of the points that say
/// something, one to a pixel of the figure.
pub(super) fn hover(
    figure: &Figure,
    size: Size,
    held: &Held,
    cache: &mut Cache,
) -> String {
    let resolved = figure.resolve(size, cache, held, Target::Vector);
    let areas = resolved.get_plot_areas();
    let placed = |x: f64, y: f64| ((x / size.width) as f32, (y / size.height) as f32);
    let mut taken = HashSet::new();
    let points = figure
        .hits(&resolved, cache)
        .points()
        .filter(|hit| {
            areas
                .get(hit.panel)
                .is_some_and(|area| {
                    area.inflate(1.0, 1.0)
                        .contains(hit.at)
                })
        })
        .filter(|hit| taken.insert((hit.at.x as i64, hit.at.y as i64)))
        .filter_map(|hit| {
            let said: Vec<String> = figure
                .tip(hit.panel, hit.mark, hit.index)
                .iter()
                .map(|(name, value)| format!("{name}: {value}"))
                .collect();
            let (x, y) = placed(hit.at.x, hit.at.y);
            (!said.is_empty()).then(|| (x, y, said.join(", ")))
        })
        .collect();
    let areas = areas
        .iter()
        .map(|area| {
            let ((left, top), (right, bottom)) =
                (placed(area.x0, area.y0), placed(area.x1, area.y1));
            [left, top, right, bottom]
        })
        .collect();
    serde_json::to_string(&Hover { areas, points }).unwrap_or_default()
}
