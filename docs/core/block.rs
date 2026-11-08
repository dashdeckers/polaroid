//! Blocks: the frames a block reads and gives, its args, the files it reads, and how it writes.

use std::path::Path;

use polaroid_core::{Block, Refusal, Sink, Write};
use polars::prelude::*;

use crate::blocks::{
    Filter,
    Join,
    Rows,
    SaveCsv,
    Scan,
    Split,
    WriteCsv,
    csv,
    input,
    polars_path,
    three,
};
use crate::temporary;

#[test]
fn a_block_names_each_frame_it_reads_and_each_it_gives() {
    assert!(Rows::INPUTS.is_empty());
    assert_eq!(Filter::INPUTS, ["frame"]);
    assert_eq!(Join::INPUTS, ["left", "right"]);
    assert_eq!(Split::OUTPUTS, ["kept", "dropped"]);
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
    let scan = Scan {
        path: "nowhere/trips.csv".to_owned(),
    };
    assert_eq!(scan.reads(), [Path::new("nowhere/trips.csv")]);
    assert!(
        scan.plan([])
            .is_ok()
    );
    let rows = Rows {
        columns: [("n".to_owned(), vec![1, 2, 3])].into(),
    };
    assert!(
        rows.reads()
            .is_empty()
    );
}

#[test]
fn a_sink_writes_into_the_file_its_caller_chooses() -> PolarsResult<()> {
    let path = temporary();
    let save = SaveCsv {
        path: "rows.csv".to_owned(),
    };
    assert_eq!(save.target(), Path::new("rows.csv"));
    let to = SinkTarget::Path(polars_path(&path));
    let Ok(plan) = save.sink(input(&three()?), to) else {
        panic!("the sink refused");
    };
    plan.collect()?;
    assert_eq!(csv(&path)?, three()?);
    std::fs::remove_file(&path).ok();
    Ok(())
}

#[test]
fn write_is_given_all_the_rows_and_may_refuse_one_of_them() -> PolarsResult<()> {
    let path = temporary();
    let write = WriteCsv {
        path: path
            .to_string_lossy()
            .into_owned(),
        append: false,
    };
    assert_eq!(write.target(), path);
    assert_eq!(write.write(three()?), Ok(()));
    assert_eq!(csv(&path)?, three()?);
    std::fs::remove_file(&path).ok();
    let refused = write
        .write(df!("n" => [1i64, -2, -3])?)
        .err();
    let row = refused.and_then(|refusal| refusal.row);
    assert_eq!(row, Some(1));
    Ok(())
}
