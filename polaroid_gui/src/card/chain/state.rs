//! How a person chose the chains of expressions to be drawn, which no file keeps.

use std::collections::HashSet;

use polaroid_builtins::Methods;
use polaroid_edit::Place;

/// What a person chose of how chains are drawn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// The calls drawn the other way than they start: laid out, or folded onto their line.
    pub(super) toggled: HashSet<Place>,
    /// The expression a call is being added to, and the namespace picked for it.
    pub(super) adding: Option<(Place, String)>,
}

/// What chains are drawn of: how a person chose them drawn, and the methods there are to call.
#[derive(Clone, Copy)]
pub struct Chains<'a> {
    pub state: &'a State,
    pub methods: &'a Methods,
}

/// What happens to how a chain is drawn.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// The call at this place is laid out, or folded onto its line.
    Toggle(Place),
    /// A call is to be added to the expression at this place, of a method of this namespace.
    Narrow(Place, String),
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
