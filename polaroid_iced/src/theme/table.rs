//! The measures of a table: its rows, its header and its columns.

use super::{extent, line, size, spacing};

/// The size of its text, and the room left and right of the text of a cell.
pub const TEXT: f32 = size::NOTE;
pub const PAD: f32 = spacing::S;
/// How many bytes of the text of a cell are set at the most: more than its column can show.
pub const LONGEST: usize = 256;
/// The height of a row, and of the names of the columns over their kinds.
pub const ROW: f32 = line(TEXT) + spacing::XS;
pub const HEADER: f32 = ROW + line(TEXT);
/// The width of a column, and how far a notch of the wheel scrolls: three rows.
pub const COLUMN: f32 = extent::S;
pub const NOTCH: f32 = 3.0 * ROW;
