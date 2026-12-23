//! What has a text that changed drawn anew as a whole where no graphics card draws.
//!
//! WORKAROUND, to look at whenever iced is updated: at the pinned revision `98bd48f` its software
//! renderer draws anew only what changed, and `Text::visible_bounds` in `graphics/src/text.rs`
//! takes a text to lie right of and below the point it is set at, also one that ends there or has
//! it in its middle. So old numbers stayed in a table, and halves of old words in a pick.
//!
//! iced's commit "Anchor cached text damage to the visible bounds" cures it. On 2026-12-23 it lay
//! on the branch `vello-cpu-reloaded` and not yet on `master`. Once the pinned revision has it,
//! this file goes, with all that `field.rs`, `narrow/list.rs` and `table/draw.rs` do for `unseen`:
//! the tests in `docs_polaroid/iced/anew.rs` tell whether they pass without it.

use std::hash::{DefaultHasher, Hash, Hasher};

use iced::Color;

/// Returns a colour that shows nothing and is another for another `text`, for a quad over it.
pub(crate) fn unseen(text: impl Hash) -> Color {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    let [red, green, blue, ..] = hasher
        .finish()
        .to_ne_bytes();
    Color::from_rgba8(red, green, blue, 0.0)
}
