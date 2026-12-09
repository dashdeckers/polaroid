//! The catalog: the category of each block the editor knows, and "Other" for the rest.

use iced::Color;
use serde_json::Value;

use crate::tags::{GREY, PALETTE, kept};

/// The kind that the `ui` of a file keeps the colours of categories under.
pub const KIND: &str = "categories";

/// The categories in the order a list shows them, each with its blocks.
pub const CATEGORIES: [(&str, &[&str]); 6] = [
    (
        "Source / Sink",
        &[
            "scan_parquet",
            "scan_csv",
            "read_excel",
            "table",
            "write_csv",
            "write_parquet",
            "write_files",
        ],
    ),
    (
        "Transform",
        &[
            "with_columns",
            "select",
            "group_by",
            "join",
            "concat",
            "concat_horizontal",
            "sort",
            "rename",
            "drop",
            "with_row_index",
            "rolling",
            "group_by_dynamic",
        ],
    ),
    (
        "Filter",
        &[
            "filter",
            "top_k",
            "bottom_k",
            "unique",
            "limit",
            "tail",
            "slice",
            "drop_nulls",
        ],
    ),
    (
        "Reshape",
        &[
            "unnest", "explode", "unpivot", "pivot",
        ],
    ),
    ("Notes", &["note"]),
    ("Plots", &["plot"]),
];

/// The category of a block the catalog has no line for, as a plugin's.
pub const OTHER: &str = "Other";

/// The blocks that stand in a group alone, as its ends.
pub const PORTS: [&str; 2] = ["input", "output"];

/// Returns the column of pictures that the gallery of `block` shows of its frame, a figure for
/// each row; none for a block that has no gallery.
pub fn pictures(block: &str) -> Option<&'static str> {
    (block == "plot").then_some("plot")
}

/// Checks whether a card of `block` that lies closed is a sheet of its Typst, and no tile.
pub fn is_sheet(block: &str) -> bool {
    block == "note"
}

/// Returns the category of `block`: its own, or "Other".
pub fn category(block: &str) -> &'static str {
    CATEGORIES
        .iter()
        .find(|(_, blocks)| blocks.contains(&block))
        .map_or(OTHER, |(category, _)| category)
}

/// Returns the colour of `category`: the one `ui` keeps, else the hue at its place from the last
/// of the palette, where tags take theirs last.
pub fn color(
    ui: &Value,
    category: &str,
) -> Color {
    let own = || {
        let at = CATEGORIES
            .iter()
            .position(|(name, _)| *name == category)?;
        let hue = PALETTE.get(PALETTE.len() - 1 - at)?;
        Some(Color::from_packed_rgb8(*hue))
    };
    kept(ui, KIND, category)
        .or_else(own)
        .unwrap_or(GREY)
}
