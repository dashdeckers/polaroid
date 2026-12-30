//! Edits of a pipeline file as data: one enum, made whole on a copy of the file or not at all.

mod add;
mod apply;
mod changed;
mod drop;
mod edit;
mod file;
mod fragment;
mod free;
mod place;
mod questions;
mod ui;

pub use self::add::{added, copied_in};
pub use self::apply::apply;
pub use self::changed::Changed;
pub use self::drop::{Carried, Onto, Slot, dropped, laid, written};
pub use self::edit::{Applied, Around, Came, Edit};
pub use self::fragment::{Fragment, copied, pasted};
pub use self::free::{free_but, free_id, free_name};
pub use self::place::{List, Place, Root, Spot};
pub use self::questions::{holes, users};
