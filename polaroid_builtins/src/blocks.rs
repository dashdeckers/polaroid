//! The built-in blocks, one module for each shape of block, and the list of them all.

mod expressions;
mod joins;
mod order;
mod sinks;
mod slices;
mod sources;
mod stacks;
mod table;
mod unique;

use polaroid_core::registry::{Entry, block, sink};

pub use self::expressions::{Filter, GroupBy, Select, WithColumns};
pub use self::joins::Join;
pub use self::order::{BottomK, Sort, TopK};
pub use self::sinks::{WriteCsv, WriteParquet};
pub use self::slices::{Limit, Slice, Tail};
pub use self::sources::{ScanCsv, ScanParquet};
pub use self::stacks::{Concat, ConcatHorizontal};
pub use self::table::Table;
pub use self::unique::Unique;

/// Returns the entry of every built-in block, for `Registry::new` beside a program's own.
pub fn blocks() -> Vec<Entry> {
    vec![
        block::<ScanParquet, _, _>("scan_parquet"),
        block::<ScanCsv, _, _>("scan_csv"),
        block::<Table, _, _>("table"),
        block::<WithColumns, _, _>("with_columns"),
        block::<Select, _, _>("select"),
        block::<Filter, _, _>("filter"),
        block::<GroupBy, _, _>("group_by"),
        block::<Join, _, _>("join"),
        block::<Concat, _, _>("concat"),
        block::<ConcatHorizontal, _, _>("concat_horizontal"),
        block::<Sort, _, _>("sort"),
        block::<TopK, _, _>("top_k"),
        block::<BottomK, _, _>("bottom_k"),
        block::<Unique, _, _>("unique"),
        block::<Limit, _, _>("limit"),
        block::<Tail, _, _>("tail"),
        block::<Slice, _, _>("slice"),
        sink::<WriteCsv, _>("write_csv"),
        sink::<WriteParquet, _>("write_parquet"),
    ]
}
