//! The catalog: the category of each block the editor knows, and "Other" for the rest.

/// The categories in the order a list shows them, each with its blocks.
pub const CATEGORIES: [(&str, &[&str]); 5] = [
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
];

/// The category of a block the catalog has no line for, as a plugin's.
pub const OTHER: &str = "Other";

/// Returns the category of `block`: its own, or "Other".
pub fn category(block: &str) -> &'static str {
    CATEGORIES
        .iter()
        .find(|(_, blocks)| blocks.contains(&block))
        .map_or(OTHER, |(category, _)| category)
}
