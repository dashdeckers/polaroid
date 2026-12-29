//! Which nodes the canvas shows: the file's own, or those of a group, and the way to them.

use std::iter;

use polaroid_core::{Document, Name, Node, NodeId};
use polaroid_edit::List;
use polaroid_work::Known;

/// What the canvas shows: the file, the inside of a group card, or a group no card stands for.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Canvas {
    #[default]
    File,
    /// The group of the card at this path, under which the workers know its nodes.
    Inside(NodeId),
    Group(Name),
}

impl Canvas {
    /// Returns the list it shows with its nodes; none where its card or its group is gone.
    pub fn nodes<'a>(
        &self,
        document: &'a Document,
        known: Option<&'a Known>,
    ) -> Option<(List, &'a [Node])> {
        let name = match self {
            Canvas::File => return Some((List::File, &document.nodes)),
            Canvas::Inside(path) => &node(document, known, path)?.block,
            Canvas::Group(name) => name.as_str(),
        };
        group(document, known, name)
    }

    /// Returns the path the workers know its node `id` by; none where no card stands for it.
    pub fn path(
        &self,
        id: &NodeId,
    ) -> Option<NodeId> {
        match self {
            Canvas::File => Some(id.clone()),
            Canvas::Inside(path) => Some(path.join(id)),
            Canvas::Group(_) => None,
        }
    }

    /// Returns the canvas one step out of it: that of the card its card is on, or the file.
    pub fn out(&self) -> Canvas {
        let Canvas::Inside(path) = self else {
            return Canvas::File;
        };
        path.as_str()
            .rsplit_once('/')
            .map_or(Canvas::File, |(out, _)| Canvas::Inside(out.into()))
    }

    /// Returns the way to it from the file: each canvas a step further in, and it the last.
    pub fn way(&self) -> Vec<Canvas> {
        let out = |canvas: &Canvas| (*canvas != Canvas::File).then(|| canvas.out());
        let mut way: Vec<Canvas> = iter::successors(Some(self.clone()), out).collect();
        way.reverse();
        way
    }
}

/// Returns the list of the group `name` with its nodes: the file's, or else one a plugin brings.
fn group<'a>(
    document: &'a Document,
    known: Option<&'a Known>,
    name: &str,
) -> Option<(List, &'a [Node])> {
    let own = document
        .groups
        .get(name)
        .map(|group| (List::Group(name.into()), group));
    let brought = || {
        let group = known?
            .groups
            .get(name)?;
        Some((List::Library(name.into()), group))
    };
    let (list, group) = own.or_else(brought)?;
    Some((list, &group.nodes))
}

/// Returns the node at `path`, found through the group cards on the way to it.
pub fn node<'a>(
    document: &'a Document,
    known: Option<&'a Known>,
    path: &NodeId,
) -> Option<&'a Node> {
    let find = |nodes: &'a [Node], id: &str| {
        nodes
            .iter()
            .find(|node| node.id.as_str() == id)
    };
    let mut ids = path
        .as_str()
        .split('/');
    let first = find(&document.nodes, ids.next()?)?;
    ids.try_fold(first, |card, id| {
        find(group(document, known, &card.block)?.1, id)
    })
}

/// Returns the path of every node the workers know: the file's, and those under each group card.
pub fn paths(
    document: &Document,
    known: Option<&Known>,
) -> Vec<NodeId> {
    let groups = document
        .groups
        .len()
        + known.map_or(0, |known| known.groups.len());
    let mut paths: Vec<NodeId> = document
        .nodes
        .iter()
        .map(|node| node.id.clone())
        .collect();
    let mut at = 0;
    while let Some(path) = paths
        .get(at)
        .cloned()
    {
        at += 1;
        // a path deeper than there are groups goes round in a ring, which a check refuses
        let depth = path
            .as_str()
            .split('/')
            .count();
        let under = Canvas::Inside(path.clone())
            .nodes(document, known)
            .filter(|_| depth <= groups);
        let under = under
            .into_iter()
            .flat_map(|(_, nodes)| nodes);
        paths.extend(under.map(|node| path.join(&node.id)));
    }
    paths
}
