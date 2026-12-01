//! Edits of a pipeline file as data: one enum, made whole on a copy of the file or not at all.

mod apply;
mod edit;
mod place;

pub use self::apply::apply;
pub use self::edit::{Applied, Around, Came, Edit};
pub use self::place::{List, Place, Root, Spot};
