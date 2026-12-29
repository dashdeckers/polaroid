//! How a person chose the chains of expressions to be drawn, which no file keeps, and what the
//! picks of their methods offer.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use polaroid_builtins::{Method, Methods};
use polaroid_chain::fits;

/// The way down to a chain or a call from whose it is, by each field, call and argument on it:
/// what tells it from every other that is drawn, and stays as calls come and go around it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Way(u64);

/// What a person chose of how chains are drawn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// What a person chose to be laid out, or to be folded onto its line: a call under its
    /// name, or the chain of an argument.
    pub(super) laid: HashMap<Way, bool>,
}

/// What the picks of a method offer: the methods that are called on an expression, and the
/// functions a chain starts from.
#[derive(Debug)]
pub struct Offers {
    pub(super) methods: Vec<Method>,
    pub(super) functions: Vec<Method>,
}

/// What chains are drawn of: how a person chose them drawn, the methods there are to call and
/// what their picks offer of them, and the way down to what is being drawn.
#[derive(Clone, Copy)]
pub struct Chains<'a> {
    pub state: &'a State,
    pub methods: &'a Methods,
    pub offers: &'a Offers,
    pub way: Way,
}

/// What happens to how a chain is drawn.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// What lies this way is laid out, or folded onto its line.
    Lay(Way, bool),
}

impl Offers {
    /// Returns what the picks offer of `methods`.
    pub fn of(methods: &Methods) -> Offers {
        let offered = |is_called| {
            fits(methods, is_called)
                .into_iter()
                .cloned()
                .collect()
        };
        Offers {
            methods: offered(true),
            functions: offered(false),
        }
    }
}

impl Default for Offers {
    fn default() -> Offers {
        Offers::of(&Methods::default())
    }
}

impl Chains<'_> {
    /// Returns whether a person chose what their way leads to laid out, if they chose.
    pub fn laid(self) -> Option<bool> {
        self.state
            .laid
            .get(&self.way)
            .copied()
    }

    /// Returns them one step down their way, at `part` of what they draw.
    pub fn within(
        self,
        part: impl Hash,
    ) -> Self {
        let mut hasher = DefaultHasher::new();
        (self.way, part).hash(&mut hasher);
        Self {
            way: Way(hasher.finish()),
            ..self
        }
    }
}

impl State {
    /// Takes in what happened to how a chain is drawn.
    pub fn update(
        &mut self,
        message: Message,
    ) {
        let Message::Lay(call, is_laid) = message;
        self.laid
            .insert(call, is_laid);
    }
}
