//! An edit as a person made it: a default that is only written whole is written before its part.

use polaroid_core::Pointer;
use polaroid_edit::{Edit, Root};
use polaroid_form::{Field, nearest};

use super::Editor;

impl Editor {
    /// Makes `edit` as a person made it: a put into a part of a default that is left out is made
    /// after a put of that default, whole. Undo is told the place the person put at.
    pub(super) fn edit(
        &mut self,
        edit: &Edit,
    ) {
        self.make(&self.whole_first(edit), edit.place());
    }

    /// Returns `edit` with each put into a part of a default that is left out made after a put of
    /// that default, whole.
    fn whole_first(
        &self,
        edit: &Edit,
    ) -> Edit {
        let shown = &self.shown;
        match edit {
            Edit::All(edits) => {
                let edits = edits
                    .iter()
                    .map(|edit| self.whole_first(edit));
                Edit::All(edits.collect())
            }
            Edit::Put(place, _) => {
                let key = match &place.root {
                    Root::Node(spot) if spot.list == shown.list => self
                        .keys
                        .of(&spot.list)
                        .get(spot.at),
                    _ => None,
                };
                let whole = key.and_then(|key| {
                    let card = shown
                        .cards
                        .get(key)?;
                    let with = Pointer::from("/with");
                    let rail = card.rail.iter();
                    rail.map(|socket| (with.join(&socket.hole), &socket.form.fields))
                        .chain([("/args".into(), &card.form.fields)])
                        .find_map(|(root, fields)| {
                            let part = place
                                .at
                                .as_str()
                                .strip_prefix(root.as_str())?;
                            let Field { whole, .. } = fields.get(nearest(fields, &part.into()))?;
                            let (at, whole) = whole.clone()?;
                            let at = format!("{}{}", root.as_str(), at.as_str());
                            Some(card.put(&at, Some(whole)))
                        })
                });
                Edit::All(
                    whole
                        .into_iter()
                        .chain([edit.clone()])
                        .collect(),
                )
            }
            edit => edit.clone(),
        }
    }
}
