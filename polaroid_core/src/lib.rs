//! The core of polaroid: a document and a registry in, Polars plans and faults out.

mod block;
mod document;
mod fault;
mod id;

pub mod names;
pub mod registry;
pub mod schema;

pub use block::{Block, Input, Sink, Write};
pub use document::{Document, Group, Node};
pub use fault::{Fault, Pointer, Refusal, Stage, caught};
pub use id::{FrameId, Name, NodeId};
pub use registry::Registry;
