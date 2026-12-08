//! The toolkit's tests: each one pins a rule of the handbook, and its name says the rule.

mod board;
mod cost;
mod edges;
mod field;
mod kit;
mod notch;
mod scrub;
mod select;
mod sign;
mod split;
mod stack;
mod switch;
mod table;
mod theme;
mod wires;

use self::kit::{Result, drag, frame, is_alike, left, now, shot, simulator};
