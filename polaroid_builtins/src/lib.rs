//! The built-ins polaroid ships with: its blocks, and Polars' options with Python's defaults.

mod blocks;
mod characters;
mod filled;
mod python;

pub use blocks::{
    BottomK,
    Concat,
    ConcatHorizontal,
    Filter,
    GroupBy,
    Join,
    Limit,
    ScanCsv,
    ScanParquet,
    Select,
    Slice,
    Sort,
    Table,
    Tail,
    TopK,
    Unique,
    WithColumns,
    WriteCsv,
    WriteParquet,
    blocks,
};
pub use filled::Filled;
pub use python::Python;
