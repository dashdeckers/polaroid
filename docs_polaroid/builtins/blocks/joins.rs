//! The join block: on equal keys, as-of by Polars' own `AsOf`, and options that reach the plan.

use polaroid_builtins::Join;
use polaroid_core::{Block, FrameId, Refusal, Stage};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::{
    Result,
    checked,
    faults_of,
    node,
    numbers,
    numbers_or_nulls,
    read_and_planned,
    sorted,
};

/// Returns the args of an as-of join on `t` whose `AsOf` is `given`.
fn asof(given: Value) -> Value {
    let on = json!([{ "Column": "t" }]);
    json!({ "left_on": on, "right_on": on, "options": { "how": { "AsOf": given } } })
}

#[test]
fn join_matches_the_rows_whose_keys_are_equal_and_is_inner_when_how_is_left_out() -> Result {
    let left = df!("a" => [1i64, 2], "x" => ["one", "two"])?;
    let right = df!("a" => [2i64, 3], "y" => ["deux", "trois"])?;
    let on = json!([{ "Column": "a" }]);
    let how = |how: &str| json!({ "left_on": on, "right_on": on, "options": { "how": how } });
    let inner = read_and_planned::<Join, 2>(how("Inner"), [&left, &right])?;
    assert_eq!(numbers(&inner, "a")?, [2]);
    let semi = read_and_planned::<Join, 2>(how("Semi"), [&left, &right])?;
    assert_eq!(semi.get_column_names(), ["a", "x"]);
    let unsaid = json!({ "left_on": on, "right_on": on });
    let unsaid = read_and_planned::<Join, 2>(unsaid, [&left, &right])?;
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
fn an_asof_join_is_a_join_whose_how_is_asof_and_needs_only_the_fields_it_changes() -> Result {
    let left = df!("t" => [1i64, 5, 10], "a" => ["x", "y", "z"])?;
    let right = df!("t" => [1i64, 4, 6], "b" => [1i64, 4, 6])?;
    let on = json!([{ "Column": "t" }]);
    let args = json!({ "left_on": on, "right_on": on, "options": { "how": { "AsOf": {} } } });
    let joined = sorted(read_and_planned::<Join, 2>(args, [&left, &right])?, "t")?;
    assert_eq!(numbers_or_nulls(&joined, "b")?, [Some(1), Some(4), Some(6)]);
    Ok(())
}

#[test]
fn an_asof_join_matches_each_row_to_the_one_before_it_within_a_tolerance() -> Result {
    let left = df!("t" => [1i64, 5, 10], "a" => ["x", "y", "z"])?;
    let right = df!("t" => [1i64, 4, 6], "b" => [1i64, 4, 6])?;
    let matched = |given: Value| -> Result<Vec<Option<i64>>> {
        let joined = read_and_planned::<Join, 2>(asof(given), [&left, &right])?;
        numbers_or_nulls(&sorted(joined, "t")?, "b")
    };
    assert_eq!(matched(json!({}))?, [Some(1), Some(4), Some(6)]);
    let unequal = json!({ "allow_eq": false });
    assert_eq!(matched(unequal)?, [None, Some(4), Some(6)]);
    let forward = json!({ "strategy": "Forward" });
    assert_eq!(matched(forward)?, [Some(1), Some(6), None]);
    let near = json!({ "tolerance": { "Float64": 1.0 } });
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
            asof(json!({ "tolerance_str": "5m" }))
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
    let by = asof(json!({ "left_by": ["g"], "right_by": ["h"] }));
    let joined = read_and_planned::<Join, 2>(by, [&left, &right])?;
    assert_eq!(numbers(&sorted(joined, "g")?, "b")?, [10, 20]);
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
    let args = asof(json!({ "tolerance_str": "1ms" }));
    let joined = sorted(read_and_planned::<Join, 2>(args, [&left, &right])?, "t")?;
    assert_eq!(numbers_or_nulls(&joined, "b")?, [Some(1), Some(4), None]);
    Ok(())
}

#[test]
fn an_asof_join_refuses_keys_that_are_not_sorted_unless_check_sortedness_is_off() -> Result {
    let left = df!("t" => [5i64, 1, 10])?;
    let right = df!("t" => [1i64, 4, 6], "b" => [1i64, 4, 6])?;
    let checked = read_and_planned::<Join, 2>(asof(json!({})), [&left, &right]);
    let why = checked
        .err()
        .map(|error| error.to_string());
    assert!(why.is_some_and(|why| why.contains("not sorted")));
    let unchecked = asof(json!({ "check_sortedness": false }));
    assert!(read_and_planned::<Join, 2>(unchecked, [&left, &right]).is_ok());
    Ok(())
}

#[test]
fn an_asof_join_with_left_by_and_right_by_over_unsorted_keys_stops_unless_check_sortedness_is_off()
-> Result {
    let left = df!("t" => [5i64, 1, 10], "g" => ["a", "a", "a"])?;
    let right = df!("t" => [1i64, 4, 6], "g" => ["a", "a", "a"], "b" => [1i64, 4, 6])?;
    let by = json!({ "left_by": ["g"], "right_by": ["g"] });
    let stopped = read_and_planned::<Join, 2>(asof(by.clone()), [&left, &right]);
    let why = "`t` of the left frame goes down here: sort the frame by it before `join`";
    assert_eq!(
        stopped
            .err()
            .map(|error| error.to_string())
            .as_deref(),
        Some(why)
    );
    let stopped = read_and_planned::<Join, 2>(asof(by.clone()), [&right, &left]);
    let why = "`t` of the right frame goes down here: sort the frame by it before `join`";
    assert_eq!(
        stopped
            .err()
            .map(|error| error.to_string())
            .as_deref(),
        Some(why)
    );
    let mut unchecked = by;
    unchecked["check_sortedness"] = json!(false);
    let joined = read_and_planned::<Join, 2>(asof(unchecked), [&left, &right])?;
    assert_eq!(numbers(&joined, "b")?, [4, 4, 6]);
    Ok(())
}

#[test]
fn an_asof_join_with_groups_sorted_within_each_and_not_overall_passes_unchanged() -> Result {
    let left = df!("t" => [2i64, 3, 0, 1], "g" => ["a", "a", "b", "b"])?;
    let right =
        df!("t" => [0i64, 3, 1, 2], "g" => ["a", "a", "b", "b"], "b" => [10i64, 13, 11, 12])?;
    let by = asof(json!({ "left_by": ["g"], "right_by": ["g"] }));
    let joined = read_and_planned::<Join, 2>(by, [&left, &right])?;
    assert_eq!(numbers(&joined, "t")?, [2, 3, 0, 1]);
    assert_eq!(
        numbers_or_nulls(&joined, "b")?,
        [
            Some(10),
            Some(13),
            None,
            Some(11)
        ]
    );
    Ok(())
}

#[test]
fn an_asof_join_with_empty_groups_has_no_groups_and_polars_checks_its_keys() -> Result {
    let left = df!("t" => [1i64, 5, 10], "g" => ["a", "a", "a"])?;
    let right = df!("t" => [1i64, 4, 6], "g" => ["a", "a", "a"], "b" => [1i64, 4, 6])?;
    let empty = asof(json!({ "left_by": [], "right_by": [] }));
    let joined = read_and_planned::<Join, 2>(empty.clone(), [&left, &right])?;
    assert_eq!(numbers(&joined, "b")?, [1, 4, 6]);
    let unsorted = df!("t" => [5i64, 1, 10], "g" => ["a", "a", "a"])?;
    let stopped = read_and_planned::<Join, 2>(empty, [&unsorted, &right]);
    let why = stopped
        .err()
        .map(|error| error.to_string());
    assert!(why.is_some_and(|why| why.contains("not sorted")));
    Ok(())
}

#[test]
fn an_asof_join_with_groups_over_a_missing_key_is_refused_at_that_key() -> Result {
    let on = json!([{ "Column": "gone" }]);
    let how = json!({ "AsOf": { "left_by": ["g"], "right_by": ["g"] } });
    let rows = json!({ "rows": { "t": [1], "g": ["a"] } });
    let found = faults_of(json!([
        node("left", "table", json!([]), rows.clone()),
        node("right", "table", json!([]), rows),
        node(
            "block",
            "join",
            json!(["left/frame", "right/frame"]),
            json!({ "left_on": on, "right_on": on, "options": { "how": how } })
        ),
    ]))?;
    assert_eq!(
        found
            .first()
            .map(|fault| (fault.0, fault.1.clone())),
        Some((Stage::Plan, Some("/left_on/0".into())))
    );
    Ok(())
}

#[test]
fn a_key_that_its_side_of_a_join_lacks_is_refused_at_that_key() -> Result {
    let key = |column: &str| json!([{ "Column": column }]);
    let refused = |left: &str, right: &str| {
        faults_of(json!([
            node(
                "left",
                "table",
                json!([]),
                json!({ "rows": { "id": [1], "amount": [2] } })
            ),
            node(
                "right",
                "table",
                json!([]),
                json!({ "rows": { "name": [1] } })
            ),
            node(
                "block",
                "join",
                json!(["left/frame", "right/frame"]),
                json!({ "left_on": key(left), "right_on": key(right) })
            ),
        ]))
    };
    for (left, right, at, why) in [
        (
            "gone",
            "name",
            "/left_on/0",
            "the left frame has no column `gone`: it has `id`, `amount`",
        ),
        (
            "id",
            "gone",
            "/right_on/0",
            "the right frame has no column `gone`: it has `name`",
        ),
    ] {
        let fault = (Stage::Plan, Some(at.into()), why.to_owned());
        assert_eq!(refused(left, right)?, [fault]);
    }
    Ok(())
}

#[test]
fn a_column_in_both_frames_gets_the_suffix_right_and_an_asof_join_keeps_one_key() -> Result {
    let left = df!("t" => [1i64, 5], "x" => [1i64, 2])?;
    let right = df!("t" => [1i64, 4], "x" => [3i64, 4])?;
    let on = json!([{ "Column": "t" }]);
    let inner = json!({ "left_on": on, "right_on": on });
    let inner = read_and_planned::<Join, 2>(inner, [&left, &right])?;
    assert_eq!(inner.get_column_names(), ["t", "x", "x_right"]);
    let asof = read_and_planned::<Join, 2>(asof(json!({})), [&left, &right])?;
    assert_eq!(asof.get_column_names(), ["t", "x", "x_right"]);
    Ok(())
}
