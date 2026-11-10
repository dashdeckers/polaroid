//! The join block: on equal keys, as-of by Polars' own `AsOf`, and options that reach the plan.

use polaroid_builtins::Join;
use polaroid_core::{Block, FrameId, Refusal, Stage};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::{Result, checked, node, numbers, numbers_or_nulls, read_and_planned};

/// Returns the args of an as-of join on `t`: `given` over every field of `AsOfOptions`.
fn asof(given: Value) -> Result<Value> {
    let mut options = serde_json::to_value(AsOfOptions::default())?;
    if let (Some(options), Value::Object(given)) = (options.as_object_mut(), given) {
        options.extend(given);
    }
    let on = json!([{ "Column": "t" }]);
    Ok(json!({ "left_on": on, "right_on": on, "options": { "how": { "AsOf": options } } }))
}

#[test]
fn join_matches_the_rows_whose_keys_are_equal_and_is_inner_when_how_is_left_out() -> Result {
    let left = df!("a" => [1i64, 2], "x" => ["one", "two"])?;
    let right = df!("a" => [2i64, 3], "y" => ["deux", "trois"])?;
    let on = json!([{ "Column": "a" }]);
    let how = |how: &str| json!({ "left_on": on, "right_on": on, "options": { "how": how } });
    let inner = read_and_planned::<Join>(how("Inner"), &left, &right)?;
    assert_eq!(numbers(&inner, "a")?, [2]);
    let semi = read_and_planned::<Join>(how("Semi"), &left, &right)?;
    assert_eq!(semi.get_column_names(), ["a", "x"]);
    let unsaid = json!({ "left_on": on, "right_on": on });
    let unsaid = read_and_planned::<Join>(unsaid, &left, &right)?;
    assert!(unsaid.equals(&inner));
    Ok(())
}

#[test]
fn build_side_of_a_join_reaches_the_plan() -> Result {
    let car = json!([{ "Column": "car" }]);
    let args = json!({ "how": "Left", "build_side": "ForceRight" });
    let pipeline = checked(json!([
        node(
            "cars",
            "rows",
            json!([]),
            json!({ "columns": { "car": [1, 2] } })
        ),
        node(
            "trips",
            "rows",
            json!([]),
            json!({ "columns": { "car": [2, 2] } })
        ),
        node(
            "joined",
            "join",
            json!(["cars/frame", "trips/frame"]),
            json!({ "left_on": car, "right_on": car, "options": args })
        ),
    ]))?;
    let frame = FrameId::try_from("joined/frame".to_owned())?;
    let plan = pipeline
        .plans(&[frame])
        .into_iter()
        .next()
        .ok_or("no plan")??;
    let DslPlan::Join { options, .. } = &plan.logical_plan else {
        return Err("no join".into());
    };
    assert_eq!(options.args.how, JoinType::Left);
    assert_eq!(
        options
            .args
            .build_side,
        Some(JoinBuildSide::ForceRight)
    );
    Ok(())
}

#[test]
fn a_join_refuses_a_slice_since_polars_sets_it_itself() -> Result {
    let args = json!({ "left_on": [], "right_on": [], "options": { "slice": [0, 1] } });
    let join: Join = serde_json::from_value(args)?;
    let why = "a join takes no `slice`: Polars sets it itself";
    assert_eq!(join.valid(), Err(Refusal::at("/options/slice", why)));
    Ok(())
}

#[test]
fn an_asof_join_is_a_join_whose_how_is_asof_with_every_field_written() -> Result {
    let left = df!("t" => [1i64, 5, 10], "a" => ["x", "y", "z"])?;
    let right = df!("t" => [1i64, 4, 6], "b" => [1i64, 4, 6])?;
    let options = json!({
        "strategy": "Backward",
        "tolerance": null,
        "tolerance_str": null,
        "left_by": null,
        "right_by": null,
        "allow_eq": true,
        "check_sortedness": true,
    });
    let on = json!([{ "Column": "t" }]);
    let args = json!({ "left_on": on, "right_on": on, "options": { "how": { "AsOf": options } } });
    let joined = read_and_planned::<Join>(args, &left, &right)?;
    assert_eq!(numbers_or_nulls(&joined, "b")?, [Some(1), Some(4), Some(6)]);
    Ok(())
}

#[test]
fn an_asof_join_matches_each_row_to_the_one_before_it_within_a_tolerance() -> Result {
    let left = df!("t" => [1i64, 5, 10], "a" => ["x", "y", "z"])?;
    let right = df!("t" => [1i64, 4, 6], "b" => [1i64, 4, 6])?;
    let matched = |given: Value| -> Result<Vec<Option<i64>>> {
        let joined = read_and_planned::<Join>(asof(given)?, &left, &right)?;
        numbers_or_nulls(&joined, "b")
    };
    // Polars' Rust default does not match equal keys, where Python's does
    assert_eq!(matched(json!({}))?, [None, Some(4), Some(6)]);
    let equal = json!({ "allow_eq": true });
    assert_eq!(matched(equal)?, [Some(1), Some(4), Some(6)]);
    let forward = json!({ "allow_eq": true, "strategy": "Forward" });
    assert_eq!(matched(forward)?, [Some(1), Some(6), None]);
    let near = json!({ "allow_eq": true, "tolerance": { "Float64": 1.0 } });
    assert_eq!(matched(near)?, [Some(1), Some(4), None]);
    Ok(())
}

#[test]
fn a_tolerance_of_time_for_a_key_of_numbers_is_a_panic_of_polars_caught_at_the_check() -> Result {
    let t = json!({ "columns": { "t": [1, 5, 10] } });
    let pipeline = checked(json!([
        node("left", "rows", json!([]), t.clone()),
        node("right", "rows", json!([]), t),
        node(
            "joined",
            "join",
            json!(["left/frame", "right/frame"]),
            asof(json!({ "tolerance_str": "5m" }))?
        ),
    ]))?;
    let faults: Vec<_> = pipeline
        .faults()
        .map(|fault| (fault.node.clone(), fault.stage))
        .collect();
    assert_eq!(faults, [(Some("joined".into()), Stage::Panic)]);
    Ok(())
}

#[test]
fn an_asof_join_matches_within_the_groups_of_left_by_and_right_by() -> Result {
    let left = df!("t" => [1i64, 1], "g" => ["a", "b"])?;
    let right = df!("t" => [0i64, 0], "h" => ["a", "b"], "b" => [10i64, 20])?;
    let by = asof(json!({ "left_by": ["g"], "right_by": ["h"] }))?;
    let joined = read_and_planned::<Join>(by, &left, &right)?;
    assert_eq!(numbers(&joined, "b")?, [10, 20]);
    Ok(())
}

#[test]
fn a_tolerance_of_an_asof_join_is_a_length_of_time_for_a_key_of_times() -> Result {
    let time = DataType::Datetime(TimeUnit::Milliseconds, None);
    let left = df!("t" => [1i64, 5, 10])?.lazy();
    let left = left
        .with_column(col("t").cast(time.clone()))
        .collect()?;
    let right = df!("t" => [1i64, 4, 6], "b" => [1i64, 4, 6])?.lazy();
    let right = right
        .with_column(col("t").cast(time))
        .collect()?;
    let args = asof(json!({ "allow_eq": true, "tolerance_str": "1ms" }))?;
    let joined = read_and_planned::<Join>(args, &left, &right)?;
    assert_eq!(numbers_or_nulls(&joined, "b")?, [Some(1), Some(4), None]);
    Ok(())
}
