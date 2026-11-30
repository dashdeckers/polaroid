//! The even grid of a layer of cells in one panel: where each cell is, and its number.

use polaroid_core::Refusal;
use zink_figure::Panel;
use zink_figure::mark::{Grid, image};

use super::items::Items;
use super::layers::Numbers;
use super::names::{Name, Ranks};
use super::ramp::Ramped;
use crate::spec::Field;

/// One axis of an even grid: its first value, the step between values, and how many there are.
struct Even {
    first: f64,
    step: f64,
    count: usize,
}

/// The paths of the items in each cell of a grid, row by row; a cell without one has none.
type Places = Vec<Option<[usize; 2]>>;

/// Draws the items at `paths` into `panel` as an image of cells coloured along `ramp`.
pub(super) fn cells(
    items: &Items,
    paths: &[[usize; 2]],
    (ramp, ranks): (Ramped, &Ranks),
    (x, y): Numbers,
    panel: &mut Panel<'static>,
) -> Result<(), Refusal> {
    if let Some((grid, places)) = grid(items, paths, ranks)? {
        let mut mark = image(grid, x, y, ramp);
        if let Some(tip) = items.tip(&places) {
            mark = mark.tip(tip);
        }
        panel.mark(mark);
    }
    Ok(())
}

/// Returns the grid of the items at `paths` and the item of each cell, none if nothing is placed.
fn grid(
    items: &Items,
    paths: &[[usize; 2]],
    [x_ranks, y_ranks]: &Ranks,
) -> Result<Option<(Grid, Places)>, Refusal> {
    let placed: Vec<(f64, f64, [usize; 2])> = paths
        .iter()
        .map(|path| {
            (
                rank(items, Field::X, x_ranks.as_deref(), path),
                rank(items, Field::Y, y_ranks.as_deref(), path),
                *path,
            )
        })
        .filter(|(x, y, _)| x.is_finite() && y.is_finite())
        .collect();
    if placed.is_empty() {
        return Ok(None);
    }
    let columns = match x_ranks {
        Some(names) => ranked(names),
        None => even(
            placed
                .iter()
                .map(|(x, _, _)| *x),
            &items.place(Field::X),
        )?,
    };
    let rows = match y_ranks {
        Some(names) => ranked(names),
        None => even(
            placed
                .iter()
                .map(|(_, y, _)| *y),
            &items.place(Field::Y),
        )?,
    };
    let mut values = vec![f64::NAN; columns.count * rows.count];
    let mut places: Places = vec![None; values.len()];
    for (x, y, path) in placed {
        let cell = rows.of(y) * columns.count + columns.of(x);
        if let (Some(value), Some(place @ None)) = (values.get_mut(cell), places.get_mut(cell)) {
            *value = items.number(Field::Hue, &path);
            *place = Some(path);
        } else {
            let [at_x, at_y] = [Field::X, Field::Y].map(|axis| {
                items
                    .text(axis, &path)
                    .unwrap_or_default()
            });
            return Err(Refusal::at(
                &items.place(Field::X),
                format!("two cells are at x {at_x} and y {at_y}: take one of them above the plot"),
            ));
        }
    }
    let grid = Grid::new(columns.count, rows.count, values)
        .map_err(|wrong| Refusal::of(wrong.to_string()))?
        .extent(columns.ends(), rows.ends());
    Ok(Some((grid, places)))
}

/// Returns the axis of a cell at each rank of `names`, those without a cell left empty.
fn ranked(names: &[Name]) -> Even {
    Even {
        first: 0.0,
        step: 1.0,
        count: names.len().max(1),
    }
}

/// Returns the even axis of `values`, refused at `at` where one is off its step.
fn even(
    values: impl Iterator<Item = f64>,
    at: &str,
) -> Result<Even, Refusal> {
    let mut sorted: Vec<f64> = values.collect();
    sorted.sort_by(f64::total_cmp);
    sorted.dedup();
    let (first, last, count) = match (sorted.first(), sorted.last()) {
        (Some(first), Some(last)) => (*first, *last, sorted.len()),
        _ => (0.0, 0.0, 1),
    };
    let step = match count {
        1 => 1.0,
        _ => (last - first) / (count - 1) as f64,
    };
    let off = sorted
        .iter()
        .enumerate()
        .find(|(i, value)| ((*value - first) / step - *i as f64).abs() > 1e-6);
    if let Some((_, value)) = off {
        return Err(Refusal::at(
            at,
            format!(
                "cells lie on an even grid, and {value} is off the steps of {step} from {first}"
            ),
        ));
    }
    Ok(Even { first, step, count })
}

impl Even {
    /// Returns the place of `value` on the axis, counted from its first value.
    fn of(
        &self,
        value: f64,
    ) -> usize {
        ((value - self.first) / self.step).round() as usize
    }

    /// Returns the outer edges of the first and the last cell.
    fn ends(&self) -> [f64; 2] {
        let half = self.step / 2.0;
        [
            self.first - half,
            self.first + (self.count - 1) as f64 * self.step + half,
        ]
    }
}

/// Returns the rank of the item at `path` among `names` on `axis`, else its number there.
fn rank(
    items: &Items,
    axis: Field,
    names: Option<&[Name]>,
    path: &[usize; 2],
) -> f64 {
    let Some(names) = names else {
        return items.number(axis, path);
    };
    items
        .name(axis, path)
        .and_then(|name| {
            names
                .iter()
                .position(|known| *known == name)
        })
        .map_or(f64::NAN, |rank| rank as f64)
}
