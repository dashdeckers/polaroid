//! Opening a file's surroundings: its plugins decided, and what is known with them.

use polaroid_work::{Answer, Ask, Library, Standing, Worker};
use polars::VERSION;
use serde_json::json;

use crate::{Result, Scratch, answer, collected, frame, keep, rows};

/// Returns the plugin `name` as it stands `standing`.
fn library(
    name: &str,
    standing: Standing,
) -> Library {
    Library {
        name: name.to_owned(),
        standing,
        asked: None,
        built: None,
    }
}

/// Writes the group `keep` as a file of the plugin `kit` in the user's directory of `scratch`.
fn kit(scratch: &Scratch) -> Result {
    let mut group = keep();
    group["polars"] = json!(VERSION);
    scratch.write("user/plugins/kit/groups/keep.json", group.to_string())
}

#[test]
fn an_opened_worker_knows_each_block_s_ports_and_schema_and_the_groups_of_the_user_s_plugins()
-> Result {
    let scratch = Scratch::new()?;
    kit(&scratch)?;
    let (_, known) = scratch.opened(&[])?;
    let join = &known.blocks["join"];
    assert_eq!(
        (&join.inputs, &join.outputs),
        (
            &vec![
                "left".to_owned(),
                "right".to_owned()
            ],
            &vec!["frame".to_owned()]
        )
    );
    assert_eq!(join.schema, json!({ "$ref": "#/$defs/Join" }));
    assert!(known.defs["Join"]["properties"].is_object());
    assert!(known.defs["Expr"].is_object());
    assert_eq!(
        known
            .groups
            .keys()
            .collect::<Vec<_>>(),
        ["kit.keep"]
    );
    assert_eq!(
        known.groups["kit.keep"]
            .nodes
            .len(),
        3
    );
    assert_eq!(
        known.libraries,
        [library(
            "kit",
            Standing::Loaded
        )]
    );
    // a plugin that brings no kernel is listed with why none of its name can be called
    let why = format!(
        "the plugin `kit` has no library in `{}`",
        scratch
            .path("user/plugins/kit")
            .display()
    );
    assert_eq!(known.kernels, [("kit".to_owned(), Err(why))]);
    assert_eq!(known.unused, [""; 0]);
    Ok(())
}

#[test]
fn a_plugin_beside_the_file_waits_for_a_person_and_loads_once_allow_names_it() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("utils")?;
    let (_, waiting) = scratch.opened(&[])?;
    // its library is a person's to decide on, which one of the user's own directory is not
    let asked = waiting
        .libraries
        .first()
        .and_then(|utils| utils.asked.clone());
    let beside = scratch.path("work/plugins/utils");
    assert!(
        asked
            .as_ref()
            .is_some_and(|asked| asked.starts_with(&beside)),
        "{asked:?}"
    );
    let built = waiting
        .libraries
        .first()
        .and_then(|utils| utils.built);
    assert!(built.is_some());
    let utils = |standing| Library {
        asked: asked.clone(),
        built,
        ..library("utils", standing)
    };
    assert_eq!(waiting.libraries, [utils(Standing::Waiting)]);
    assert!(
        waiting
            .kernels
            .iter()
            .all(|(_, options)| options.is_err())
    );
    let (_, allowed) = scratch.opened(&["utils"])?;
    assert_eq!(allowed.libraries, [utils(Standing::Loaded)]);
    assert!(
        !allowed
            .kernels
            .is_empty()
    );
    for (name, options) in &allowed.kernels {
        assert!(
            name.starts_with("utils.") && options.is_ok(),
            "{name}: {options:?}"
        );
    }
    Ok(())
}

#[test]
fn a_plugin_a_person_allowed_and_polaroid_refuses_is_told_with_its_library() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("copy")?;
    let (_, waiting) = scratch.opened(&[])?;
    let copy = waiting
        .libraries
        .into_iter()
        .next()
        .ok_or("the plugin is found")?;
    assert!(copy.asked.is_some());
    let (_, allowed) = scratch.opened(&["copy"])?;
    let why = "is named `copy`, but its library describes the plugin `utils`";
    let refused = Library {
        standing: Standing::Refused(why.to_owned()),
        ..copy
    };
    assert_eq!(allowed.libraries, [refused]);
    Ok(())
}

#[test]
fn a_name_in_allow_that_is_no_plugin_beside_the_file_refuses_the_open() -> Result {
    let scratch = Scratch::new()?;
    let mut worker = scratch.worker()?;
    let open = Ask::Open {
        file: Some(scratch.path("work/pipeline.json")),
        allow: vec!["nope".to_owned()],
    };
    let Answer::Refused(why) = answer(&mut worker, open)? else {
        return Err("the open is refused".into());
    };
    assert!(why.contains("nope"), "{why}");
    Ok(())
}

#[test]
fn a_file_never_saved_opens_with_the_plugins_of_the_user_alone() -> Result {
    let scratch = Scratch::new()?;
    kit(&scratch)?;
    scratch.install("utils")?;
    let mut worker = scratch.worker()?;
    let open = Ask::Open {
        file: None,
        allow: Vec::new(),
    };
    let Answer::Known(known) = answer(&mut worker, open)? else {
        return Err("the file is opened".into());
    };
    assert_eq!(
        known.libraries,
        [library(
            "kit",
            Standing::Loaded
        )]
    );
    Ok(())
}

#[test]
fn a_worker_with_no_user_directory_opens_with_the_program_s_blocks_and_says_why_it_has_no_plugin()
-> Result {
    let why = "there is no home directory: set POLAROID_USER_DIRECTORY";
    let mut worker = Worker::new(polaroid_builtins::blocks(), Err(why.to_owned()));
    let open = Ask::Open {
        file: None,
        allow: Vec::new(),
    };
    let Answer::Known(known) = answer(&mut worker, open)? else {
        return Err("the file is opened".into());
    };
    assert!(
        known
            .blocks
            .contains_key("table")
    );
    assert!(
        known
            .libraries
            .is_empty()
            && known
                .groups
                .is_empty()
    );
    assert_eq!(known.unused, [why]);
    Ok(())
}

#[test]
fn a_file_opened_again_keeps_the_rows_that_were_collected_while_its_plugins_are_the_same() -> Result
{
    let scratch = Scratch::new()?;
    kit(&scratch)?;
    let mut worker = scratch.worker()?;
    let open = |file| Ask::Open {
        file,
        allow: Vec::new(),
    };
    let page = Ask::Rows {
        frame: frame("rows/frame")?,
        from: 0,
        len: 50,
    };
    answer(&mut worker, open(None))?;
    collected(
        &mut worker,
        json!({ "nodes": [rows()] }),
        &["rows/frame"],
        |_| (),
    )?;
    let named = open(Some(scratch.path("work/pipeline.json")));
    answer(&mut worker, named.clone())?;
    assert!(matches!(
        answer(&mut worker, page.clone())?,
        Answer::Rows(_)
    ));

    let mut group = keep();
    group["polars"] = json!(VERSION);
    scratch.write("user/plugins/kit/groups/more.json", group.to_string())?;
    answer(&mut worker, named)?;
    assert!(matches!(answer(&mut worker, page)?, Answer::Refused(_)));
    Ok(())
}
