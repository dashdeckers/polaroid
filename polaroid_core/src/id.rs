//! What names a node, a frame, and an expression, a value or a group; and which ids are refused.

use std::borrow::Borrow;
use std::collections::HashSet;
use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The id of a node in its list, or the path of a node under a use: `left/keep`.
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct NodeId(String);

/// One output of a node, written `node/output`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
pub struct FrameId {
    pub node: NodeId,
    pub output: String,
}

/// The name of an expression, a value or a group: the three share one set of names.
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct Name(String);

impl NodeId {
    /// The node `id` under this use: `left` and `keep` give `left/keep`.
    pub fn join(
        &self,
        id: &NodeId,
    ) -> NodeId {
        NodeId(format!("{}/{}", self.0, id.0))
    }

    /// The id as it is written.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Why the ids of one list cannot stand together, if they cannot: the first id refused.
    pub fn refused<'a>(ids: impl IntoIterator<Item = &'a NodeId>) -> Option<String> {
        let mut seen = HashSet::new();
        ids.into_iter()
            .find_map(|id| match id.as_str() {
                "" => Some("a node has an empty id".to_owned()),
                held if held.contains('/') => Some(format!("the id `{id}` holds a `/`")),
                held => (!seen.insert(held)).then(|| format!("two nodes have the id `{id}`")),
            })
    }
}

impl FrameId {
    /// The output `output` of the node `node`.
    pub fn new(
        node: NodeId,
        output: &str,
    ) -> FrameId {
        FrameId {
            node,
            output: output.to_owned(),
        }
    }
}

impl Name {
    /// The name as it is written.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Why the names of a file cannot stand together, if they cannot: the first name refused.
    pub fn refused<'a>(names: impl IntoIterator<Item = &'a Name>) -> Option<String> {
        let mut seen = HashSet::new();
        names
            .into_iter()
            .find_map(|name| match name.as_str() {
                "" => Some("a name is empty".to_owned()),
                held => (!seen.insert(held)).then(|| format!("two things are called `{name}`")),
            })
    }
}

impl TryFrom<String> for FrameId {
    type Error = String;

    /// Split at the last `/`, so a node may be a path; a text without one is no frame.
    fn try_from(written: String) -> Result<FrameId, String> {
        match written.rsplit_once('/') {
            Some((node, output)) => Ok(FrameId::new(node.into(), output)),
            None => Err(format!("a frame is written `node/output`, not `{written}`")),
        }
    }
}

impl From<FrameId> for String {
    fn from(frame: FrameId) -> String {
        frame.to_string()
    }
}

impl From<&str> for NodeId {
    fn from(id: &str) -> NodeId {
        NodeId(id.to_owned())
    }
}

impl From<&str> for Name {
    fn from(name: &str) -> Name {
        Name(name.to_owned())
    }
}

impl fmt::Display for NodeId {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for FrameId {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        write!(f, "{}/{}", self.node, self.output)
    }
}

impl fmt::Display for Name {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A map of names is looked up by a block's text, which may name a group.
impl Borrow<str> for Name {
    fn borrow(&self) -> &str {
        &self.0
    }
}
