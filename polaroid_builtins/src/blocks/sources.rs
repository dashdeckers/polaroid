//! Blocks that make a frame and have no input: scans of files on this machine, and a table.

mod csv;
mod parquet;
mod table;

pub use self::csv::ScanCsv;
pub use self::parquet::ScanParquet;
pub use self::table::Table;
