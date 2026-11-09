//! The core of polaroid: a document and a registry in, Polars plans and faults out.

mod block;
mod check;
mod document;
mod fault;
mod id;
mod pipeline;

pub mod names;
pub mod registry;
pub mod schema;

pub use block::{Block, Folder, Input, Sink, Write, WriteFiles};
pub use check::{OUTPUT_FOLDER, POLAROID_FOLDER, check, overlaps, relative};
pub use document::{Document, Group, Node};
pub use fault::{Fault, Pointer, Refusal, Stage, caught};
pub use id::{FrameId, Name, NodeId};
pub use pipeline::{Checked, Pipeline, State, Writing};
pub use registry::Registry;
