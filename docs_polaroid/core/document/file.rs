//! Loading reads a file only, and only as far as its JSON reads.

use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use polaroid_core::{Document, Fault, Stage};

use super::refused;
use crate::temporary;

/// Returns the fault of a path that is there but is not a file.
fn no_file(path: &std::path::Path) -> Result<(), Fault> {
    Err(Fault::new(
        Stage::File,
        format!("{}: it is not a file", path.display()),
    ))
}

#[test]
fn a_directory_is_not_read_and_is_refused_as_no_file() {
    let path = temporary();
    std::fs::create_dir(&path).ok();
    assert_eq!(Document::load(&path).map(drop), no_file(&path));
    std::fs::remove_dir(&path).ok();
}

#[test]
fn a_fifo_is_refused_before_it_is_opened_so_loading_it_does_not_wait_for_a_writer() {
    let path = temporary();
    let made = Command::new("mkfifo")
        .arg(&path)
        .status()
        .map(|status| status.success());
    assert_eq!(made.ok(), Some(true));
    let (send, receive) = mpsc::channel();
    let fifo = path.clone();
    thread::spawn(move || send.send(Document::load(&fifo).map(drop)));
    let loaded = receive.recv_timeout(Duration::from_secs(10));
    std::fs::remove_file(&path).ok();
    assert_eq!(loaded, Ok(no_file(&path)));
}

#[test]
fn a_megabyte_that_is_not_json_is_refused_at_its_first_byte() {
    let path = temporary();
    std::fs::write(&path, vec![0xff; 1 << 20]).ok();
    let loaded = Document::load(&path).map(drop);
    std::fs::remove_file(&path).ok();
    assert_eq!(loaded, refused(&path, 1, 1, "expected value").map(drop));
}
