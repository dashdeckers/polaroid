//! The core of polaroid: a document, a registry and kernels in, Polars plans and faults out.

mod block;
mod check;
mod document;
mod fault;
mod id;
mod pipeline;

pub mod kernels;
pub mod names;
pub mod registry;
pub mod schema;

pub use block::{Block, Directory, Input, Sink, Write, WriteFiles, globbed, read_from};
pub use check::{POLAROID_DIRECTORY, always_enabled, check, overlaps, relative};
pub use document::{Document, Group, Node, Unread, read};
pub use fault::{Fault, Pointer, Refusal, Stage, caught, first_paragraph};
pub use id::{FrameId, Name, NodeId};
pub use kernels::Kernels;
pub use names::series;
pub use pipeline::{Checked, Pipeline, State, Writing};
pub use registry::Registry;
