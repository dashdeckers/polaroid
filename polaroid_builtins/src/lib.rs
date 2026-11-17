//! The built-ins polaroid ships with: its blocks, and Polars' options with Python's defaults.

mod blocks;
mod characters;
mod filled;
mod python;

pub use blocks::{
    BottomK,
    Concat,
    ConcatHorizontal,
    Drop,
    DropNulls,
    Explode,
    Filter,
    GroupBy,
    GroupByDynamic,
    Join,
    Limit,
    Note,
    Pivot,
    ReadExcel,
    Rename,
    Rolling,
    ScanCsv,
    ScanParquet,
    ScanPath,
    Select,
    Slice,
    Sort,
    Table,
    Tail,
    TopK,
    Unique,
    Unnest,
    Unpivot,
    WithColumns,
    WithRowIndex,
    WriteCsv,
    WriteFiles,
    WriteParquet,
    blocks,
};
pub use filled::Filled;
pub use python::Python;
