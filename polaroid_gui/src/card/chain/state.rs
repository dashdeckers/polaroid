//! How a person chose the chains of expressions to be drawn, which no file keeps.

use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};

use polaroid_builtins::Methods;

/// The way down to a chain or a call from whose it is, by each field, call and argument on it:
/// what tells it from every other that is drawn, and stays as calls come and go around it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Way(u64);

/// What a person chose of how chains are drawn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// The calls drawn the other way than they start: laid out, or folded onto their line.
    pub(super) toggled: HashSet<Way>,
    /// The expression a call is being added to, and the namespace picked for it.
    pub(super) adding: Option<(Way, String)>,
}

/// What chains are drawn of: how a person chose them drawn, the methods there are to call, and
/// the way down to what is being drawn.
#[derive(Clone, Copy)]
pub struct Chains<'a> {
    pub state: &'a State,
    pub methods: &'a Methods,
    pub way: Way,
}

/// What happens to how a chain is drawn.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// The call this way is laid out, or folded onto its line.
    Toggle(Way),
    /// A call is to be added to the expression this way, of a method of this namespace.
    Narrow(Way, String),
}

impl Chains<'_> {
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
        match message {
            Message::Toggle(call) => {
                if !self
                    .toggled
                    .remove(&call)
                {
                    self.toggled
                        .insert(call);
                }
            }
            Message::Narrow(expr, namespace) => self.adding = Some((expr, namespace)),
        }
    }
}
