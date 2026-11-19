//! The columns of one layer's channels, each found by its name in the mark.

use super::Shape;

/// The columns of one layer's channels, and how deep its items are.
pub(crate) struct Channels {
    /// The place of the layer in the args, such as `/layers/0`.
    pub at: String,
    /// The column of each position, by its name in the mark.
    pub positions: Vec<(&'static str, Shape)>,
    /// The column of `colour`.
    pub colour: Option<Shape>,
    /// The column of `series`.
    pub series: Option<Shape>,
    /// The column of each tip.
    pub tips: Vec<Shape>,
    /// The depth of the deepest position, which every item is at.
    pub depth: usize,
    /// The name of the first of the deepest positions, whose lists the others follow.
    pub deepest: &'static str,
}

impl Channels {
    /// Returns each channel with its name in the layer: the positions, colour, series and tips.
    pub(crate) fn each(&self) -> Vec<(String, &Shape)> {
        let positions = self
            .positions
            .iter()
            .map(|(name, shape)| (name.to_string(), shape));
        let keys = [
            ("colour", &self.colour),
            ("series", &self.series),
        ]
        .into_iter()
        .filter_map(|(name, shape)| {
            shape
                .as_ref()
                .map(|shape| (name.to_owned(), shape))
        });
        let tips = self
            .tips
            .iter()
            .enumerate()
            .map(|(j, shape)| (format!("tip/{j}"), shape));
        positions
            .chain(keys)
            .chain(tips)
            .collect()
    }

    /// Returns the column of the channel `name`: a position, `colour` or `series`.
    pub(crate) fn get(
        &self,
        name: &str,
    ) -> Option<&Shape> {
        match name {
            "colour" => self.colour.as_ref(),
            "series" => self.series.as_ref(),
            _ => self
                .positions
                .iter()
                .find_map(|(position, shape)| (*position == name).then_some(shape)),
        }
    }
}
