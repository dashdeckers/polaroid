//! The sheets of the notes shown: which are to be set, and what was set of them.

use super::{Deed, Editor};
use crate::Picture;

impl Editor {
    /// Returns the Typst of each sheet shown that is neither set nor on its way, which the
    /// program sets from now; what was set for a sheet that is shown no more is let go.
    pub(super) fn sets(&mut self) -> Vec<Deed> {
        let shown: Vec<&String> = self
            .shown
            .cards
            .values()
            .filter_map(|card| {
                Some(
                    &card
                        .sheet
                        .as_ref()?
                        .markup,
                )
            })
            .collect();
        let sheets = &mut self.told.sheets;
        sheets.retain(|markup, _| shown.contains(&markup));
        let unset = shown
            .into_iter()
            .filter(|markup| !sheets.contains_key(*markup));
        let sets = Vec::from_iter(unset.cloned());
        sheets.extend(
            sets.iter()
                .map(|markup| (markup.clone(), None)),
        );
        sets.into_iter()
            .map(Deed::Set)
            .collect()
    }

    /// Takes in the picture that `markup` was `set` as, or why Typst refuses it.
    pub(super) fn sheet(
        &mut self,
        markup: String,
        set: Result<Picture, String>,
    ) {
        self.told
            .sheets
            .insert(markup, Some(set));
    }
}
