//! The built-in blocks, one module for each shape of block, and the list of them all.

mod columns;
mod expressions;
mod files;
mod joins;
mod lengths;
mod note;
mod order;
mod pivot;
mod selectors;
mod shapes;
mod sinks;
mod slices;
mod sources;
mod stacks;
mod unique;
mod windows;

use polaroid_core::registry::{Entry, block, sink, write_files};

pub use self::columns::{Drop, DropNulls, Rename, WithRowIndex};
pub use self::expressions::{Filter, GroupBy, Select, WithColumns};
pub use self::files::WriteFiles;
pub use self::joins::Join;
pub use self::note::Note;
pub use self::order::{BottomK, Sort, TopK};
pub use self::pivot::Pivot;
pub use self::shapes::{Explode, Unnest, Unpivot};
pub use self::sinks::{WriteCsv, WriteParquet};
pub use self::slices::{Limit, Slice, Tail};
pub use self::sources::{ReadExcel, ScanCsv, ScanParquet, ScanPath, Table};
pub use self::stacks::{Concat, ConcatHorizontal};
pub use self::unique::Unique;
pub use self::windows::{GroupByDynamic, Rolling};

/// Returns the entry of every built-in block, for `Registry::new` beside a program's own.
pub fn blocks() -> Vec<Entry> {
    vec![
        block::<ScanParquet, _, _>("scan_parquet"),
        block::<ScanCsv, _, _>("scan_csv"),
        block::<ReadExcel, _, _>("read_excel"),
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
        block::<Rename, _, _>("rename"),
        block::<Drop, _, _>("drop"),
        block::<DropNulls, _, _>("drop_nulls"),
        block::<WithRowIndex, _, _>("with_row_index"),
        block::<Unnest, _, _>("unnest"),
        block::<Explode, _, _>("explode"),
        block::<Unpivot, _, _>("unpivot"),
        block::<Rolling, _, _>("rolling"),
        block::<GroupByDynamic, _, _>("group_by_dynamic"),
        block::<Pivot, _, _>("pivot"),
        block::<Note, _, _>("note"),
        sink::<WriteCsv, _>("write_csv"),
        sink::<WriteParquet, _>("write_parquet"),
        write_files::<WriteFiles, _>("write_files"),
    ]
}
