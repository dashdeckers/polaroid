//! The directory a run gives a block that writes many files: names inside it, each file new.

use polaroid_run::Mode;
use serde_json::json;

use crate::{Result, node, place, text, writing, wrote};

/// Returns the why of a run of a block that creates `names` in the directory `plots`, if it fails.
fn making(names: &[&str]) -> Result<(Option<String>, crate::core_tests::blocks::Scratch)> {
    let (scratch, output) = place()?;
    let args = json!({ "directory": "plots", "names": names });
    let pipeline = writing(vec![node(
        "make",
        "makes",
        json!(["rows/frame"]),
        args,
    )])?;
    let why = wrote(&pipeline, &["make"], &output, Mode::Direct).map(|fault| fault.why);
    Ok((why, scratch))
}

#[test]
fn create_refuses_a_name_that_is_absolute_has_a_dotdot_or_a_colon_or_names_nothing() -> Result {
    let cases = [
        ("/x.txt", "is absolute"),
        ("../x.txt", "has a `..`"),
        ("a/../../x.txt", "has a `..`"),
        ("c:x.txt", "has a `:`"),
        ("", "names nothing"),
        ("./", "names nothing"),
    ];
    for (name, wrong) in cases {
        let why = format!(
            "cannot create `{name}`: it {wrong}, and must be a relative path inside its directory"
        );
        assert_eq!(making(&[name])?.0, Some(why), "{name}");
    }
    Ok(())
}

#[test]
fn create_makes_the_directories_of_a_name_and_refuses_a_name_used_twice() -> Result {
    let (twice, _scratch) = making(&["day/0.txt", "day/0.txt"])?;
    assert!(twice.is_some_and(|why| why.starts_with("cannot create `day/0.txt`: ")));
    // a name of the block's own may be anything `relative` allows, even `.polaroid_run`
    let (why, scratch) = making(&["day/0.txt", ".polaroid_run"])?;
    assert_eq!(why, None);
    let plots = scratch
        .0
        .join("out/plots");
    assert_eq!(text(&plots.join("day/0.txt")), Some("day/0.txt".to_owned()));
    assert_eq!(
        text(&plots.join(".polaroid_run")),
        Some(".polaroid_run".to_owned())
    );
    Ok(())
}
