//! The files of a history: an ordinary archive, changed whole or not at all.

use std::fs::{self, File};
use std::io::{Read, Write};

use polaroid_history::History;
use serde_json::json;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::{Result, Scratch, TIME, drawn, pipeline, set};

#[test]
fn a_history_is_an_ordinary_archive_of_pipeline_files_in_a_directory_beside_its_own() -> Result {
    let scratch = Scratch::new()?;
    let document = pipeline(1)?;
    document.save(scratch.file())?;
    scratch
        .window()?
        .set(&document, "one", TIME)?;

    let mut inside: Vec<_> = fs::read_dir(scratch.inside(""))?
        .map(|entry| Ok(entry?.file_name()))
        .collect::<Result<_>>()?;
    inside.sort();
    assert_eq!(
        inside,
        [
            ".gitignore",
            "history.zip",
            "lock"
        ]
    );
    // git leaves alone what this says, itself too, until a person says otherwise
    let ignore = scratch.inside(".gitignore");
    assert_eq!(fs::read_to_string(&ignore)?, "*\n");
    fs::write(&ignore, "lock\n")?;
    set(&mut scratch.window()?, ["two"])?;
    assert_eq!(fs::read_to_string(&ignore)?, "lock\n");

    let mut archive = ZipArchive::new(File::open(scratch.inside("history.zip"))?)?;
    let mut kept = String::new();
    archive
        .by_name("1.json")?
        .read_to_string(&mut kept)?;
    assert_eq!(kept, fs::read_to_string(scratch.file())?);
    Ok(())
}

#[test]
fn a_history_of_this_form_reads_and_a_pipeline_that_does_not_is_of_another_version() -> Result {
    let scratch = Scratch::new()?;
    let texts = [
        serde_json::to_string(&pipeline(1)?)?,
        "[]".to_owned(),
    ];
    let sums = texts
        .each_ref()
        .map(|text| crc32fast::hash(text.as_bytes()));
    let checkpoint = |id, parent, message, branches, labels, crc32| {
        json!({ "id": id, "parent": parent, "message": message, "time": TIME,
            "branches": branches, "labels": labels, "crc32": crc32 })
    };
    let list = json!({
        "place": { "here": 2, "branch": "main" },
        "list": [
            checkpoint(2, json!(1), "two", json!(["main"]), json!(["sent"]), sums[1]),
            checkpoint(1, json!(null), "one", json!([]), json!([]), sums[0]),
        ],
        "gone": { "3": 2 },
    });
    fs::create_dir(scratch.inside(""))?;
    let mut archive = ZipWriter::new(File::create(scratch.inside("history.zip"))?);
    for (name, text) in [
        ("history-1.json", &list.to_string()),
        ("1.json", &texts[0]),
        ("2.json", &texts[1]),
    ] {
        archive.start_file(name, SimpleFileOptions::default())?;
        archive.write_all(text.as_bytes())?;
    }
    archive.finish()?;

    let mut window = scratch.window()?;
    assert_eq!(drawn(&mut window)?, ["two on one main #sent", "one"]);
    let ids: Vec<_> = window
        .checkpoints()?
        .iter()
        .map(|checkpoint| checkpoint.id)
        .collect();
    assert_eq!(window.here(), Some(ids[0]));
    assert_eq!(window.document(ids[1])?, pipeline(1)?);
    let why = window
        .document(ids[0])
        .err()
        .unwrap_or_default();
    assert!(
        why.starts_with("another version of polaroid wrote this checkpoint"),
        "{why}"
    );
    Ok(())
}

#[test]
fn a_wrong_bit_never_gives_another_pipeline_than_the_one_that_was_set() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let documents = [
        pipeline(1)?,
        pipeline(2)?,
        pipeline(3)?,
    ];
    let mut ids = Vec::new();
    for document in &documents {
        window.set(document, "", TIME)?;
        ids.extend(window.here());
    }
    let whole = fs::read(scratch.inside("history.zip"))?;
    let mut given = 0;
    for at in 0..8 * whole.len() {
        let mut wrong = whole.clone();
        wrong[at / 8] ^= 1 << (at % 8);
        // a disk flushes a file that is written over
        fs::remove_file(scratch.inside("history.zip"))?;
        fs::write(scratch.inside("history.zip"), wrong)?;
        for (id, document) in ids
            .iter()
            .zip(&documents)
        {
            if let Ok(read) = window.document(*id) {
                assert_eq!(read, *document, "bit {at}");
                given += 1;
            }
        }
    }
    assert!(given > 0);
    Ok(())
}

#[test]
fn a_damaged_checkpoint_costs_itself_alone_and_the_next_one_is_set_beside_it() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let ids = set(&mut window, ["one", "two", "three"])?;
    let path = scratch.inside("history.zip");
    let whole = fs::read(&path)?;
    let mut archive = ZipArchive::new(File::open(&path)?)?;
    let two = archive.by_name("2.json")?;
    let packed = two
        .data_start()
        .ok_or("it lies in the archive")?;
    // its header, itself as it is packed, and its length in the table, without which it reads still
    for (at, is_there) in [
        (two.header_start(), false),
        (packed + 8, false),
        (two.central_header_start() + 22, true),
    ] {
        let mut wrong = whole.clone();
        wrong[at as usize] ^= 1;
        fs::write(&path, wrong)?;
        set(&mut window, ["next"])?;
        set(&mut window, ["and next"])?;
        let are_there = ids.map(|id| {
            window
                .document(id)
                .is_ok()
        });
        assert_eq!(are_there, [true, is_there, true], "byte {at}");
        // nor is what follows taken along by a wrong length, again with every change
        assert!(
            fs::metadata(&path)?.len() < 2 * whole.len() as u64,
            "byte {at}"
        );
    }
    Ok(())
}

#[test]
fn a_change_that_cannot_be_written_leaves_the_history_as_it_was() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let [one] = set(&mut window, ["one"])?;
    let before = fs::read(scratch.inside("history.zip"))?;
    fs::create_dir(scratch.inside("new"))?;
    assert!(set(&mut window, ["two"]).is_err());
    assert!(
        window
            .delete(one)
            .is_err()
    );
    assert_eq!(fs::read(scratch.inside("history.zip"))?, before);
    assert_eq!(
        (drawn(&mut window)?, window.here()),
        (vec!["one main".to_owned()], Some(one))
    );

    // what a program that was killed left half written is in the way of nothing
    fs::remove_dir(scratch.inside("new"))?;
    fs::write(scratch.inside("new"), &before[..before.len() / 2])?;
    set(&mut window, ["two"])?;
    assert!(
        !scratch
            .inside("new")
            .exists()
    );
    Ok(())
}

#[test]
fn a_save_while_the_archive_is_away_puts_no_empty_one_in_its_place() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let [one, _] = set(&mut window, ["one", "two"])?;
    window.go(one)?;
    fs::rename(scratch.inside("history.zip"), scratch.inside("away.zip"))?;
    window.rest()?;
    assert!(
        !scratch
            .inside("history.zip")
            .exists()
    );
    fs::rename(scratch.inside("away.zip"), scratch.inside("history.zip"))?;
    window.rest()?;
    assert_eq!(drawn(&mut window)?, ["two on one main", "one"]);
    Ok(())
}

#[test]
fn a_history_that_does_not_read_is_refused_and_stays() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    set(&mut window, ["one"])?;
    // an archive as a later polaroid may write it, whose list has another name
    let mut later = ZipWriter::new(File::create(scratch.inside("history.zip"))?);
    later.start_file("history-2.json", SimpleFileOptions::default())?;
    later.finish()?;
    let before = fs::read(scratch.inside("history.zip"))?;
    assert!(History::open(&scratch.file()).is_err());
    assert!(
        window
            .checkpoints()
            .is_err()
    );
    assert!(set(&mut window, ["two"]).is_err());
    assert_eq!(fs::read(scratch.inside("history.zip"))?, before);
    // once it is moved away, the window begins another one
    fs::remove_file(scratch.inside("history.zip"))?;
    set(&mut window, ["two"])?;
    assert_eq!(drawn(&mut window)?, ["two main"]);
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_link_where_a_file_of_the_history_belongs_is_refused_and_not_followed() -> Result {
    let scratch = Scratch::new()?;
    let elsewhere = Scratch::new()?;
    set(&mut elsewhere.window()?, ["one"])?;
    let before = fs::read(elsewhere.inside("history.zip"))?;
    std::os::unix::fs::symlink(
        elsewhere.inside(""),
        scratch
            .0
            .join("plant.json.history"),
    )?;
    assert!(
        scratch
            .window()
            .is_err()
    );
    fs::remove_file(
        scratch
            .0
            .join("plant.json.history"),
    )?;
    let mut window = scratch.window()?;
    fs::create_dir(scratch.inside(""))?;
    std::os::unix::fs::symlink(
        elsewhere.inside("history.zip"),
        scratch.inside("history.zip"),
    )?;
    assert!(set(&mut window, ["two"]).is_err());
    assert_eq!(fs::read(elsewhere.inside("history.zip"))?, before);
    Ok(())
}

#[cfg(unix)]
#[test]
fn who_may_not_read_the_pipeline_file_may_not_read_its_history() -> Result {
    use std::os::unix::fs::PermissionsExt;
    let scratch = Scratch::new()?;
    pipeline(1)?.save(scratch.file())?;
    fs::set_permissions(scratch.file(), fs::Permissions::from_mode(0o600))?;
    set(&mut scratch.window()?, ["one"])?;
    let mode = fs::metadata(scratch.inside("history.zip"))?
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
    Ok(())
}
