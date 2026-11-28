//! `agg_lists` inside a query: `group_by().agg`, `select` and `over`, in both engines.

use polars::prelude::*;

use super::{agg_lists, frame, kwargs};
use crate::columns::{array_dtype, list_dtype};
use crate::results::lists_of;
use crate::{ENGINES, Result, collected};

/// Returns the frame of the keys 1, 2, 1 and the lists [1, 2], [8], [3, 4] of `inner` floats.
fn sample(inner: DataType) -> Result<LazyFrame> {
    let rows: [&[f64]; 3] = [
        &[1.0, 2.0],
        &[8.0],
        &[3.0, 4.0],
    ];
    frame(&[1, 2, 1], &rows, &list_dtype(inner))
}

#[test]
fn in_group_by_agg_each_group_gets_one_list_of_the_planned_dtype_in_both_engines() -> Result {
    let plan = sample(DataType::Float32)?
        .group_by_stable([col("g")])
        .agg([
            agg_lists(kwargs(2, "mean"), col("v"))?.alias("mean"),
            agg_lists(kwargs(2, "count"), col("v"))?.alias("count"),
        ]);
    let planned = plan
        .clone()
        .collect_schema()?;
    for engine in ENGINES {
        let got = collected(plan.clone(), engine)?;
        assert_eq!(got.schema(), &planned);
        let means = lists_of(&plan, engine, "mean")?;
        assert_eq!(
            means,
            [
                vec![Some(2.0), Some(3.0)],
                vec![Some(8.0), None]
            ]
        );
        let counts = lists_of(&plan, engine, "count")?;
        assert_eq!(
            counts,
            [
                vec![Some(2.0), Some(2.0)],
                vec![Some(1.0), Some(0.0)]
            ]
        );
    }
    let float32 = list_dtype(DataType::Float32);
    assert_eq!(planned.get("mean"), Some(&float32));
    let uint32 = list_dtype(DataType::UInt32);
    assert_eq!(planned.get("count"), Some(&uint32));
    Ok(())
}

#[test]
fn in_select_the_whole_column_is_one_group_and_gives_one_row() -> Result {
    let mean = agg_lists(kwargs(2, "mean"), col("v"))?;
    let plan = sample(DataType::Float64)?.select([mean]);
    for engine in ENGINES {
        assert_eq!(lists_of(&plan, engine, "v")?, [vec![Some(4.0), Some(3.0)]]);
    }
    Ok(())
}

#[test]
fn over_a_key_every_row_gets_the_list_of_its_group_in_both_engines() -> Result {
    let mean = agg_lists(kwargs(2, "mean"), col("v"))?.over([col("g")])?;
    let plan = sample(DataType::Float64)?.select([mean]);
    let expected = [
        vec![Some(2.0), Some(3.0)],
        vec![Some(8.0), None],
        vec![Some(2.0), Some(3.0)],
    ];
    for engine in ENGINES {
        assert_eq!(lists_of(&plan, engine, "v")?, expected);
    }
    Ok(())
}

#[test]
fn a_group_left_empty_by_a_filter_gets_selections_of_none_in_both_engines() -> Result {
    let kept = col("v").filter(col("w").eq(lit(0)));
    let plan = sample(DataType::Float64)?
        .group_by_stable([col("g")])
        .agg([agg_lists(
            kwargs(2, "count"),
            kept,
        )?]);
    for engine in ENGINES {
        let counts = lists_of(&plan, engine, "v")?;
        assert_eq!(
            counts,
            [
                vec![Some(1.0), Some(1.0)],
                vec![Some(0.0), Some(0.0)]
            ]
        );
    }
    Ok(())
}

#[test]
fn a_frame_of_no_rows_gives_no_groups_and_in_select_one_list_of_selections_of_none() -> Result {
    let rows = sample(DataType::Float64)?.filter(col("w").gt(lit(10)));
    let count = agg_lists(kwargs(2, "count"), col("v"))?;
    let grouped = rows
        .clone()
        .group_by([col("g")])
        .agg([count.clone()]);
    let selected = rows.select([count]);
    for engine in ENGINES {
        assert_eq!(collected(grouped.clone(), engine)?.height(), 0);
        let none = vec![Some(0.0), Some(0.0)];
        assert_eq!(lists_of(&selected, engine, "v")?, [none]);
    }
    Ok(())
}

#[test]
fn in_with_columns_the_one_list_of_the_whole_column_is_broadcast_over_every_row() -> Result {
    let mean = agg_lists(kwargs(2, "mean"), col("v"))?.alias("mean");
    let plan = sample(DataType::Float64)?.with_columns([mean]);
    let expected = vec![vec![Some(4.0), Some(3.0)]; 3];
    for engine in ENGINES {
        assert_eq!(lists_of(&plan, engine, "mean")?, expected);
    }
    Ok(())
}

#[test]
fn an_array_column_gives_an_array_per_group_and_one_of_another_width_is_refused_at_plan() -> Result
{
    let two = array_dtype(DataType::Float64, 2);
    let rows = frame(&[1, 1], &[&[1.0, 2.0], &[3.0, 4.0]], &two)?;
    let plan = |list_length| -> Result<LazyFrame> {
        let mean = agg_lists(kwargs(list_length, "mean"), col("v"))?;
        Ok(rows
            .clone()
            .group_by([col("g")])
            .agg([mean]))
    };
    for engine in ENGINES {
        let got = collected(plan(2)?, engine)?;
        assert_eq!(
            got.column("v")?
                .dtype(),
            &two
        );
        assert_eq!(
            lists_of(&plan(2)?, engine, "v")?,
            [vec![Some(2.0), Some(3.0)]]
        );
    }
    let why = plan(3)?
        .collect_schema()
        .err()
        .map(|error| error.to_string())
        .unwrap_or_default();
    let text = "agg_lists: list_length=3 does not match the Array width 2";
    assert!(why.contains(text), "{why}");
    Ok(())
}

#[test]
fn many_groups_give_the_same_lists_in_both_engines_with_keys_sorted_or_not() -> Result {
    let keys = (0..4000)
        .map(|i| i % 20)
        .collect::<Vec<i32>>();
    let rows = (0..4000)
        .map(|i| {
            [
                f64::from(i),
                f64::from(i) + 1.0,
            ]
        })
        .collect::<Vec<_>>();
    let rows = rows
        .iter()
        .map(|row| &row[..])
        .collect::<Vec<_>>();
    let unsorted = frame(&keys, &rows, &list_dtype(DataType::Float64))?;
    let sorted = unsorted
        .clone()
        .sort(["g"], SortMultipleOptions::default());
    let expected = (0..20)
        .map(|k| {
            vec![
                Some(f64::from(k) + 1990.0),
                Some(f64::from(k) + 1991.0),
            ]
        })
        .collect::<Vec<_>>();
    for rows in [unsorted, sorted] {
        let mean = agg_lists(kwargs(2, "mean"), col("v"))?;
        let plan = rows
            .group_by([col("g")])
            .agg([mean])
            .sort(["g"], SortMultipleOptions::default());
        for engine in ENGINES {
            assert_eq!(lists_of(&plan, engine, "v")?, expected);
        }
    }
    Ok(())
}
