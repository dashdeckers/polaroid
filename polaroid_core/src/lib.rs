//! The core of polaroid: a document and a registry in, Polars plans and faults out.

mod document;
mod fault;
mod id;

pub use document::{Document, Group, Node};
pub use fault::{Fault, Pointer, Refusal, Stage, caught};
pub use id::{FrameId, Name, NodeId};
