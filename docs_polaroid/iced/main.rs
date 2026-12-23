//! The toolkit's tests: each one pins a rule of the handbook, and its name says the rule.

mod anew;
mod apart;
mod board;
mod cost;
mod edges;
mod either;
mod field;
mod hold;
mod kit;
mod menu;
mod notch;
mod reserve;
mod scrub;
mod select;
mod sign;
mod split;
mod stack;
mod switch;
mod table;
mod theme;
mod wires;

use self::kit::{
    Result,
    drag,
    focused,
    frame,
    is_alike,
    left,
    moved,
    now,
    pressed,
    shot,
    simulator,
    step_back,
};
