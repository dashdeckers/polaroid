//! One card's facts: all that its view needs of its node, and the edits that are made of it.

use iced::{Point, Rectangle, Size};
use polaroid_core::names::taken;
use polaroid_core::{FrameId, Node, NodeId, Pointer, State, always_enabled};
use polaroid_edit::{Edit, List, Place, Root, Spot};
use polaroid_iced::Icon;
use polaroid_work::Known;
use serde_json::{Value, json};

use super::gallery::thumb;
use super::ports::{Input, Output, ports};
use super::stands::stands;
use super::{Canvas, Form, Gallery, Given, Sheet, Status, Table, icon};
use crate::card::BESIDE;
use crate::catalog;
use crate::theme::{card, tile};

/// One card's facts: all its view needs, so the view reads no file and asks no question.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub spot: Spot,
    pub id: NodeId,
    pub block: String,
    /// What its block says of itself, which the open card shows.
    pub help: Option<String>,
    pub bounds: Rectangle,
    pub is_open: bool,
    /// False where its node is switched off, and hands its first input on.
    pub is_enabled: bool,
    /// Whether its head has a switch: its node can be switched off, or is off.
    pub has_switch: bool,
    pub status: Status,
    /// Why it is faulty, or what it waits for.
    pub wrong: Option<String>,
    /// The place of the arg that its check found that with, where it is about one.
    pub fault: Option<Place>,
    pub inputs: Vec<Input>,
    pub outputs: Vec<Output>,
    /// Which of its outputs it shows, as its `ui` names it: the first where it names none.
    pub shows: usize,
    pub is_stopped: bool,
    /// Whether a stop, here or elsewhere, leaves its node or one in its group out of a Run.
    pub is_left_out: bool,
    /// Whether the newest check found that its node writes.
    pub writes: bool,
    /// Its form where it is open; a tile has none.
    pub form: Form,
    /// What it gives the holes of its node, where it is open; a tile has none.
    pub rail: Vec<Socket>,
    /// The tags it has through the names its node uses, and a group card those of the nodes in it.
    pub through: Vec<String>,
    /// The table of the output it shows, where it is open and the columns are told.
    pub table: Option<Table>,
    /// The gallery of the output it shows, where it is open and its block draws pictures.
    pub gallery: Option<Gallery>,
    /// The sheet of a note, which it is in place of a tile while it lies closed.
    pub sheet: Option<Sheet>,
    /// The newest figure held of the output it shows, which lies small on its plate.
    pub thumb: Option<crate::Picture>,
    /// What lies on its plate while it holds no figure: a box on a line, or the nodes of its group.
    pub icon: Icon,
    /// The canvas of the group it stands for; none for the card of a block.
    pub opens: Option<Canvas>,
    /// The number of its kind, which the cards it stacks with share; a note has none.
    pub kind: Option<usize>,
    /// How many cards lie at its place as one stack, itself among them.
    pub stack: usize,
}

/// What a card gives a hole of its node.
#[derive(Clone, Debug, PartialEq)]
pub struct Socket {
    pub hole: String,
    /// Where what it holds is written: in the `with` of its node, or in the defaults of a group.
    pub place: Place,
    /// What the hole is given, else its default, as the field it stands in would hold it.
    pub form: Form,
    /// Whether an arg of its node reads the hole, or the group its node is a card of.
    pub is_read: bool,
    /// Whether the node gives the hole anything, null too.
    pub is_given: bool,
}

impl Card {
    /// Returns the facts of `node`, which stands at `spot` and lies at `place`, as it is `given`:
    /// the card that stood there `before` hands on its form, which is costly to make of a long
    /// list and which most of what happens does not change.
    pub(super) fn new(
        spot: Spot,
        node: &Node,
        place: Point,
        given: &Given,
        before: Option<Card>,
    ) -> Card {
        let Given { document, told, .. } = *given;
        let (known, check) = (told.known(), told.check.as_ref());
        let (inputs, outputs) = ports(node, given.nodes, document, known);
        let path = given
            .chosen
            .canvas
            .path(&node.id);
        let check = check.zip(path.as_ref());
        let found = check.and_then(|(check, path)| {
            check
                .nodes
                .get(path)
        });
        let ui = |key: &str| node.ui.get(key);
        let is_set = |key: &str| ui(key).and_then(Value::as_bool) == Some(true);
        let is_open = is_set("open");
        let sheet = catalog::is_sheet(&node.block).then(|| Sheet::new(node, given));
        let size = sheet
            .as_ref()
            .filter(|_| !is_open)
            .map_or_else(|| area(node), Sheet::size);
        let shows = ui("frame")
            .and_then(Value::as_str)
            .and_then(|shown| {
                outputs
                    .iter()
                    .position(|output| output == shown)
            });
        let kept = before
            .filter(|card| card.is_open && card.block == node.block)
            .map(|card| card.form);
        // no worker reads the Typst of a note
        let refused = match &sheet {
            Some(Sheet {
                set: Some(Err(why)),
                ..
            }) => Some(why),
            _ => None,
        };
        let typst = Pointer::from("/typst");
        let fault = found.and_then(|found| match &found.state {
            State::Faulty(fault) | State::Incomplete(fault) => fault.at.as_ref(),
            State::Sound => None,
        });
        let fault = fault.or(refused.map(|_| &typst));
        let form = match is_open {
            true => Form::new(node, fault, given, kept),
            false => Form::default(),
        };
        let group = document
            .groups
            .get(node.block.as_str())
            .or_else(|| {
                known?
                    .groups
                    .get(&node.block)
            });
        let mut rail: Vec<Socket> = Vec::new();
        if is_open {
            let anything = json!(true);
            let defs = known.map_or(&Value::Null, |known| &known.defs);
            let offer = known.and_then(|known| {
                known
                    .blocks
                    .get(&node.block)
            });
            let schema = offer.map_or(&anything, |offer| &offer.schema);
            let read = taken(document, defs, schema, &node.args)
                .into_iter()
                .chain(taken(
                    document,
                    defs,
                    &json!({ "type": "boolean" }),
                    &node.enabled,
                ))
                .map(|(hole, schema)| (hole, schema, true));
            // a card of a group gives what the group reads, as the check found its holes
            let holes = told
                .check
                .as_ref()
                .and_then(|check| {
                    check
                        .holes
                        .get(node.block.as_str())?
                        .as_ref()
                        .ok()
                });
            let inner = holes
                .and_then(|holes| holes["properties"].as_object())
                .into_iter()
                .flatten()
                .map(|(hole, schema)| (hole.clone(), schema.clone(), true));
            let stray = node
                .with
                .keys()
                .map(|hole| (hole.clone(), anything.clone(), false));
            // what a node in a group leaves open is asked by that group, but for a card of a group
            let outer = match &spot.list {
                List::Group(name) if group.is_none() => document
                    .groups
                    .get_key_value(name),
                _ => None,
            };
            for (hole, schema, is_read) in read
                .chain(inner)
                .chain(stray)
            {
                if rail
                    .iter()
                    .all(|socket| socket.hole != hole)
                {
                    let given = node.with.get(&hole);
                    let open = outer.filter(|_| given.is_none());
                    let default = open
                        .map(|(_, group)| group)
                        .or(group)
                        .and_then(|group| {
                            group
                                .defaults
                                .get(&hole)
                        });
                    let (root, at) = match open {
                        Some((name, _)) => (
                            Root::File,
                            Pointer::from("/groups")
                                .join(name.as_str())
                                .join("defaults"),
                        ),
                        None => (Root::Node(spot.clone()), "/with".into()),
                    };
                    let is_in_file = given.is_some() || open.is_some() || default.is_none();
                    let held = given
                        .or(default)
                        .unwrap_or(&Value::Null);
                    let methods = &told.methods;
                    rail.push(Socket {
                        form: Form::under(document, methods, defs, &schema, held, is_in_file),
                        place: Place {
                            root,
                            at: at.join(&hole),
                        },
                        is_given: given.is_some(),
                        hole,
                        is_read,
                    });
                }
            }
        }
        let fault = fault.map(|at| Place {
            root: Root::Node(spot.clone()),
            at: format!("/args{}", at.as_str())
                .as_str()
                .into(),
        });
        let columns = |nth: usize| {
            let read = found?
                .inputs
                .get(nth)?
                .as_ref()?;
            told.check
                .as_ref()?
                .columns(read)
        };
        let input = |(nth, name): (usize, String)| Input {
            name,
            reads: node
                .inputs
                .get(nth)
                .cloned()
                .flatten(),
            columns: columns(nth)
                .into_iter()
                .flat_map(|columns| columns.iter_names())
                .map(|name| name.to_string())
                .collect(),
        };
        let outputs: Vec<Output> = outputs
            .into_iter()
            .map(|output| Output::new(node, output, given))
            .collect();
        let shows = shows.unwrap_or_default();
        let inside = check
            .filter(|_| group.is_some())
            .and_then(|(check, path)| {
                let under = format!("{path}/");
                check
                    .nodes
                    .iter()
                    .find_map(|(at, found)| {
                        let id = at
                            .as_str()
                            .strip_prefix(&under)?;
                        let State::Faulty(fault) = &found.state else {
                            return None;
                        };
                        // an `input` that the file does not wire is faulty by the wire of the card
                        let is_fed = !id.contains('/')
                            && super::node(document, known, at).is_some_and(|node| {
                                node.block == "input"
                                    && node
                                        .inputs
                                        .iter()
                                        .all(Option::is_none)
                            });
                        Some(match is_fed {
                            true => fault.why.clone(),
                            false => format!("in `{id}`: {}", fault.why),
                        })
                    })
            });
        let inside = inside.or(refused.cloned());
        let (status, wrong) = stands(found, inside, path.as_ref(), &node.args, &outputs, given);
        let is_left_out = path
            .as_ref()
            .is_some_and(|path| {
                let under = format!("{path}/");
                given
                    .stopped
                    .keys()
                    .any(|node| {
                        node == path
                            || node
                                .as_str()
                                .starts_with(&under)
                    })
            });
        let gallery = outputs
            .get(shows)
            .filter(|_| is_open)
            .and_then(|output| Gallery::new(&node.block, output, given));
        let table = outputs
            .get(shows)
            .filter(|_| is_open && gallery.is_none())
            .and_then(|output| Table::new(output, given));
        let thumb = outputs
            .get(shows)
            .and_then(|output| thumb(output, told));
        // off by a plain `false`, or by a name that a check resolved to it
        let is_enabled = node.enabled != json!(false) && found.is_none_or(|found| found.is_enabled);
        let ports = known
            .and_then(|known| {
                known
                    .blocks
                    .get(&node.block)
            })
            .map(|offer| (offer.inputs.len(), offer.outputs.len()));
        // a block no worker told of has a switch, as the core lets it be off
        let is_always_on =
            (group.is_some() || ports.is_some()) && always_enabled(&node.block, ports).is_some();
        let name = || {
            Canvas::Group(
                node.block
                    .as_str()
                    .into(),
            )
        };
        let writes = found.is_some_and(|found| found.writes);
        // by its path where it has one, so that what the workers told of its nodes is shown
        let opens = group.map(|_| path.map_or_else(name, Canvas::Inside));
        Card {
            spot,
            id: node.id.clone(),
            block: node.block.clone(),
            help: known.and_then(|known| help(known, &node.block)),
            bounds: Rectangle::new(place, size),
            is_open,
            is_enabled,
            has_switch: !is_enabled || !is_always_on,
            status,
            wrong,
            fault,
            inputs: inputs
                .into_iter()
                .enumerate()
                .map(input)
                .collect(),
            outputs,
            shows,
            is_stopped: is_set("stopped"),
            is_left_out,
            writes,
            form,
            rail,
            through: Vec::new(),
            table,
            gallery,
            sheet,
            thumb,
            icon: group.map_or_else(icon::block, |group| icon::group(&group.nodes)),
            opens,
            kind: None,
            stack: 1,
        }
    }

    /// Returns the output it shows, or none where its node gives no frame.
    pub fn shown(&self) -> Option<&Output> {
        self.outputs
            .get(self.shows)
    }

    /// Returns the edit that puts `value` at `at` of its node, or takes out what is there.
    pub fn put(
        &self,
        at: &str,
        value: Option<Value>,
    ) -> Edit {
        let place = Place {
            root: Root::Node(self.spot.clone()),
            at: at.into(),
        };
        Edit::Put(place, value)
    }

    /// Returns the edit that has its input `nth` read `frame`, or nothing.
    pub fn wire(
        &self,
        nth: usize,
        frame: Option<&FrameId>,
    ) -> Edit {
        self.put(&format!("/inputs/{nth}"), Some(json!(frame)))
    }

    /// Returns the edit that sets what its node's `ui` says at `at`, where to say nothing is no.
    pub fn set(
        &self,
        at: &str,
        is_set: bool,
    ) -> Edit {
        self.put(at, is_set.then(|| json!(true)))
    }
}

/// Returns how large the card of `node` lies: as a tile, or where it is open, as its `ui` says.
/// Where that says no height, one with a gallery has room for the least figure.
pub(super) fn area(node: &Node) -> Size {
    let side = |key: &str, open: f32, least: f32| {
        let side = node.ui[key].as_f64();
        side.map_or(open, |side| least.max(side as f32))
    };
    let tall =
        catalog::pictures(&node.block).map_or(card::OPEN.height, |_| card::FIGURE.height + BESIDE);
    match node.ui["open"] == true {
        true => Size::new(
            side("w", card::OPEN.width, card::LEAST.width),
            side("h", tall, card::LEAST.height),
        ),
        false => tile::SIZE,
    }
}

/// Returns what `block` says of itself: the description of its schema, or of what that refers to.
fn help(
    known: &Known,
    block: &str,
) -> Option<String> {
    let schema = &known
        .blocks
        .get(block)?
        .schema;
    let referred = schema["$ref"]
        .as_str()
        .and_then(|at| at.strip_prefix("#/$defs/"))
        .map_or(schema, |name| &known.defs[name]);
    referred["description"]
        .as_str()
        .map(str::to_owned)
}
