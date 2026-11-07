//! The core of polaroid: a document and a registry in, Polars plans and faults out.

mod fault;
mod id;

pub use fault::{Fault, Pointer, Refusal, Stage, caught};
pub use id::{FrameId, Name, NodeId};
