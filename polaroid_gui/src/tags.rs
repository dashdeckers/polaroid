//! Tags: what a name or a node of the file carries, the colour of each, and the edits of them.

mod dots;
mod edit;
mod list;
mod picker;
mod state;

use std::collections::BTreeMap;

use iced::Color;
use polaroid_core::{Document, Name, Node, Pointer};
use polaroid_edit::{List, Place, Root, Spot};
use serde_json::Value;

pub use self::dots::{dot, dots};
pub use self::edit::{repainted, retagged, ticked};
pub use self::list::list;
pub use self::picker::popped;
pub use self::state::{Message, State};

/// The hues a tag takes, each made out on every surface, light and dark.
pub const PALETTE: [u32; 9] = [
    0x3B82C4, 0xCF6400, 0x2E9140, 0xE03131, 0xB750CF, 0x8D6E63, 0xD43D7A, 0x6F8500, 0x0C8599,
];

/// The colour of a tag whose colour the file does not write.
/// The kind that the `ui` of a file keeps the colours of tags under.
pub const TAGS: &str = "tags";
pub const GREY: Color = Color::from_rgb8(0x80, 0x80, 0x80);

/// What carries tags: an expression, a value or a group by its name, or a node where it stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Carrier {
    Name(Name),
    Node(Spot),
}

/// What tags are drawn of: what is open for them, and the file.
#[derive(Clone, Copy)]
pub struct Tags<'a> {
    pub state: &'a State,
    pub document: &'a Document,
}

impl Carrier {
    /// Returns where its tags are kept: in the `ui` of the file by its name, or in its node's own.
    pub(super) fn place(&self) -> Place {
        match self {
            Carrier::Name(name) => Place {
                root: Root::File,
                at: Pointer::from("/ui/tags").join(name.as_str()),
            },
            Carrier::Node(spot) => Place {
                root: Root::Node(spot.clone()),
                at: "/ui/tags".into(),
            },
        }
    }

    /// Returns the tags it carries in `document`, in the order it was given them.
    pub fn tags<'a>(
        &self,
        document: &'a Document,
    ) -> Vec<&'a str> {
        let kept = match self {
            Carrier::Name(name) => &document.ui["tags"][name.as_str()],
            Carrier::Node(spot) => {
                node(document, spot).map_or(&Value::Null, |node| &node.ui["tags"])
            }
        };
        kept.as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect()
    }
}

/// Returns the node of the file or of a group of it that stands at `spot`.
fn node<'a>(
    document: &'a Document,
    spot: &Spot,
) -> Option<&'a Node> {
    let nodes = match &spot.list {
        List::File => &document.nodes,
        List::Group(name) => {
            &document
                .groups
                .get(name)?
                .nodes
        }
        List::Library(_) => return None,
    };
    nodes.get(spot.at)
}

/// Returns all that may carry a tag in `document`: each name its `ui` tags, and each node.
pub(super) fn carriers(document: &Document) -> impl Iterator<Item = Carrier> + '_ {
    let names = document.ui["tags"]
        .as_object()
        .into_iter()
        .flat_map(|tags| tags.keys())
        .map(|name| Carrier::Name(name.as_str().into()));
    let spots = |list: List, nodes: &[Node]| {
        (0..nodes.len()).map(move |at| {
            Carrier::Node(Spot {
                list: list.clone(),
                at,
            })
        })
    };
    let groups = document
        .groups
        .iter()
        .flat_map(move |(name, group)| spots(List::Group(name.clone()), &group.nodes));
    names
        .chain(spots(List::File, &document.nodes))
        .chain(groups)
}

/// Returns every tag in use in `document` by its name, with how many carry it.
pub fn all(document: &Document) -> BTreeMap<&str, usize> {
    let mut all = BTreeMap::new();
    for carrier in carriers(document) {
        for tag in carrier.tags(document) {
            *all.entry(tag)
                .or_default() += 1;
        }
    }
    all
}

/// Returns the colour that `ui` keeps for `name` among its `kind`, written `#rrggbb`.
pub fn kept(
    ui: &Value,
    kind: &str,
    name: &str,
) -> Option<Color> {
    let written = ui["colors"][kind][name]
        .as_str()?
        .strip_prefix('#')?;
    let packed = u32::from_str_radix(written, 16).ok()?;
    Some(Color::from_packed_rgb8(packed))
}

/// Returns the colour of `tag` as the `ui` of the file keeps it, or grey.
pub fn color(
    ui: &Value,
    tag: &str,
) -> Color {
    kept(ui, TAGS, tag).unwrap_or(GREY)
}
