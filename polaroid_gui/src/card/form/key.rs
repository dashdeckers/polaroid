//! The field of the key of an entry of a map.

use iced::{Element, Widget};
use polaroid_edit::{Edit, Place};
use polaroid_iced::theme::field::Tone;
use polaroid_iced::theme::font;
use polaroid_iced::{field as typed_in, leave};
use serde_json::{Map, Value};

use super::Looks;
use super::control::columns;
use crate::card::Message;

/// Returns the field of `name`, the key of one of the `entries` of the map at `place`: with each
/// keystroke the map is put with what is typed in place of `name`, each entry at its place. A
/// name that another entry has is not put, and stays as it is typed until the field is left. Where
/// columns are `offered`, it is a pick of those that have no entry yet.
pub(super) fn key<'a>(
    name: String,
    entries: &'a Map<String, Value>,
    place: Place,
    offered: &[String],
    looks: Looks<'a>,
) -> Element<'a, Message> {
    // the pointer of no value, so what is typed as a name shows in no field of a value
    let at = place
        .at
        .join("")
        .join(&name);
    let typed = looks
        .typed
        .filter(|(typed, _)| **typed == at)
        .map(|(_, text)| text);
    let shown = typed
        .unwrap_or(&name)
        .to_owned();
    let is_taken = {
        let name = name.clone();
        move |text: &str| text != name && entries.contains_key(text)
    };
    let held = name.clone();
    let put = move |to: &str| {
        let named = |key: &String| match *key == name {
            true => to.to_owned(),
            false => key.clone(),
        };
        let entries = entries
            .iter()
            .map(|(key, value)| (named(key), value.clone()));
        Edit::Put(place.clone(), Some(entries.collect()))
    };
    if !offered.is_empty() {
        let free = offered
            .iter()
            .filter(|column| !is_taken(column))
            .cloned()
            .collect();
        return columns(&shown, free, move |picked| match is_taken(&picked) {
            true => put(&held),
            false => put(&picked),
        });
    }
    let tone = match is_taken(&shown) {
        true => Tone::Unsaved,
        false => Tone::Given,
    };
    let field = typed_in("name", shown, tone)
        .font(font::MONO)
        .on_input(move |text| {
            let edit = (!is_taken(&text)).then(|| put(&text));
            Message::Wrote(at.clone(), text, edit)
        });
    leave(field, Message::Left).boxed()
}
