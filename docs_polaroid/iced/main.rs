//! The toolkit's tests: each one pins a rule of the handbook, and its name says the rule.

mod aim;
mod anew;
mod apart;
mod board;
mod cost;
mod edges;
mod either;
mod field;
mod hear;
mod hint;
mod kit;
mod menu;
mod notch;
mod pointing;
mod press;
mod reserve;
mod scrub;
mod select;
mod sign;
mod split;
mod stack;
mod switch;
mod table;
mod target;
mod theme;
mod wires;
mod wrap;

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
