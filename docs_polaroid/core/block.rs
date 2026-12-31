//! Blocks: the frames a block reads and gives, its args, the files it reads, and how it writes.

use std::fs::File;
use std::path::{Path, PathBuf};

use polaroid_core::{Block, Refusal, Sink, Write, WriteFiles};
use polars::prelude::*;

use crate::blocks::{
    Filter,
    Join,
    Rows,
    SaveCsv,
    Scan,
    Scratch,
    Split,
    WriteCsv,
    WriteEach,
    csv,
    input,
    sunk,
    three,
};
use crate::temporary;

#[test]
fn a_port_is_called_frame_unless_its_block_names_it() {
    assert!(Rows::INPUTS.is_empty());
    // the filter names no port, the join its inputs alone, and the split its outputs alone
    assert_eq!((Filter::INPUTS, Filter::OUTPUTS), (["frame"], ["frame"]));
    assert_eq!(
        (Join::INPUTS, Join::OUTPUTS),
        (["left", "right"], ["frame"])
    );
    assert_eq!(
        (Split::INPUTS, Split::OUTPUTS),
        (["frame"], ["kept", "dropped"])
    );
}

#[test]
fn plan_is_given_each_input_and_gives_a_plan_for_each_output() -> PolarsResult<()> {
    let split = Split {
        predicate: col("n").gt(lit(1)),
    };
    let Ok([kept, dropped]) = split.plan([input(&three()?)]) else {
        panic!("the split refused");
    };
    assert_eq!(kept.collect()?, df!("n" => [2i64, 3])?);
    assert_eq!(dropped.collect()?, df!("n" => [1i64])?);
    Ok(())
}

#[test]
fn plan_finds_the_columns_of_each_output_from_frames_without_rows() -> PolarsResult<()> {
    let left = df!("id" => [0i64; 0], "price" => [0.0; 0])?;
    let right = df!("id" => [0i64; 0], "name" => [""; 0])?;
    let join = Join {
        on: "id".to_owned(),
    };
    let Ok([mut joined]) = join.plan([input(&left), input(&right)]) else {
        panic!("the join refused");
    };
    let names: Vec<String> = joined
        .collect_schema()?
        .iter_names()
        .map(|name| name.to_string())
        .collect();
    assert_eq!(names, ["id", "price", "name"]);
    Ok(())
}

#[test]
fn a_rule_about_columns_is_a_refusal_of_plan_at_its_arg() -> PolarsResult<()> {
    let join = Join {
        on: "id".to_owned(),
    };
    let refused = join
        .plan([
            input(&three()?),
            input(&three()?),
        ])
        .err();
    let why = "the left frame has no column `id`";
    assert_eq!(refused, Some(Refusal::at("/on", why)));
    Ok(())
}

#[test]
fn valid_judges_the_args_alone() {
    let none = Filter {
        predicates: Vec::new(),
    };
    let one = Filter {
        predicates: vec![col("n").gt(lit(1))],
    };
    let why = "a filter needs a predicate";
    assert_eq!(none.valid(), Err(Refusal::at("/predicates", why)));
    assert_eq!(one.valid(), Ok(()));
}

#[test]
fn reads_names_the_files_a_block_reads_and_its_plan_opens_none() {
    let mut scan = Scan {
        path: "nowhere/trips.csv".into(),
    };
    assert_eq!(
        scan.reads(),
        [(&mut PathBuf::from("nowhere/trips.csv"), false)]
    );
    assert!(
        scan.plan([])
            .is_ok()
    );
    let mut rows = Rows {
        columns: [("n".to_owned(), vec![1, 2, 3])].into(),
    };
    assert!(
        rows.reads()
            .is_empty()
    );
}

#[test]
fn a_sink_names_its_file_and_the_format_polars_writes_it_in() -> PolarsResult<()> {
    let path = temporary();
    let save = SaveCsv {
        path: "rows.csv".to_owned(),
    };
    assert_eq!(save.target(), Path::new("rows.csv"));
    let file = File::create(&path)?;
    sunk(three()?.lazy(), save.format(), file)?;
    assert_eq!(csv(&path)?, three()?);
    std::fs::remove_file(&path).ok();
    Ok(())
}

#[test]
fn write_is_given_all_the_rows_and_the_open_file_and_may_refuse_a_row() -> PolarsResult<()> {
    let path = temporary();
    let write = WriteCsv {
        path: "rows.csv".to_owned(),
        reads: Vec::new(),
    };
    assert_eq!(write.target(), Path::new("rows.csv"));
    assert_eq!(write.write(three()?, File::create(&path)?), Ok(()));
    assert_eq!(csv(&path)?, three()?);
    let refused = write
        .write(df!("n" => [1i64, -2, -3])?, File::create(&path)?)
        .err();
    std::fs::remove_file(&path).ok();
    let row = refused.and_then(|refusal| refusal.row);
    assert_eq!(row, Some(1));
    Ok(())
}

#[test]
fn write_files_creates_each_file_by_its_name_through_the_directory() -> PolarsResult<()> {
    let directory = Scratch::new();
    let each = WriteEach {
        directory: "numbers".to_owned(),
    };
    assert_eq!(each.target(), Path::new("numbers"));
    assert_eq!(each.write(three()?, &directory), Ok(()));
    let texts = ["0.txt", "1.txt", "2.txt"].map(|name| directory.text(name));
    assert_eq!(texts, ["1", "2", "3"].map(|n| Some(n.to_owned())));
    Ok(())
}
