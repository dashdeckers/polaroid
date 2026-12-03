//! The wire between a window and a worker: a length, a head in JSON, rows in Arrow.

use std::io::{Cursor, ErrorKind, Read, Write};

use polars::prelude::{DataFrame, IpcReader, IpcWriter, SerReader, SerWriter};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::answer::Answer;
use crate::ask::Ask;

/// A message of the wire: its head travels as JSON, the rows it carries as Arrow after it.
pub trait Message: Serialize + DeserializeOwned {
    /// Returns the rows the message carries beside its head, if it is one that carries rows.
    fn rows(&mut self) -> Option<&mut DataFrame> {
        None
    }
}

impl Message for Ask {}

impl Message for Answer {
    fn rows(&mut self) -> Option<&mut DataFrame> {
        match self {
            Answer::Rows(rows) => Some(&mut rows.rows),
            _ => None,
        }
    }
}

/// Writes `message`: the length of the rest, then its head and its rows, each after its length.
pub fn send(
    out: &mut impl Write,
    message: &mut impl Message,
) -> Result<(), String> {
    let mut body = Vec::new();
    let head = serde_json::to_vec(message).map_err(|e| format!("a message is no JSON: {e}"))?;
    part(&mut body, &head);
    if let Some(rows) = message.rows() {
        let mut arrow = Vec::new();
        IpcWriter::new(&mut arrow)
            .finish(rows)
            .map_err(|e| format!("rows could not be written as Arrow: {e}"))?;
        part(&mut body, &arrow);
    }
    let length = (body.len() as u64).to_le_bytes();
    out.write_all(&length)
        .and_then(|()| out.write_all(&body))
        .map_err(|e| format!("a message could not be sent: {e}"))
}

/// Reads one message, or none where the stream ends before it begins.
pub fn receive<M: Message>(input: &mut impl Read) -> Result<Option<M>, String> {
    let unread = |e| format!("a message could not be received: {e}");
    let mut length = [0; 8];
    match input.read_exact(&mut length) {
        Err(e) if e.kind() == ErrorKind::UnexpectedEof => return Ok(None),
        ended => ended.map_err(unread)?,
    }
    let length = u64::from_le_bytes(length);
    let mut body = Vec::new();
    input
        .take(length)
        .read_to_end(&mut body)
        .map_err(unread)?;
    if body.len() as u64 != length {
        let read = body.len();
        return Err(format!(
            "a message of {length} bytes ended after {read} bytes"
        ));
    }
    let mut rest = body.as_slice();
    let head = parted(&mut rest)?;
    let mut message: M =
        serde_json::from_slice(head).map_err(|e| format!("a message's head is not read: {e}"))?;
    match (message.rows(), rest.is_empty()) {
        (None, true) => {}
        (Some(rows), false) => {
            *rows = IpcReader::new(Cursor::new(parted(&mut rest)?))
                .finish()
                .map_err(|e| format!("rows could not be read as Arrow: {e}"))?;
        }
        (None, false) => return Err("rows came with a message that carries none".to_owned()),
        (Some(_), true) => return Err("a message that carries rows came without them".to_owned()),
    }
    Ok(Some(message))
}

/// Adds `bytes` to `body`, after their length.
fn part(
    body: &mut Vec<u8>,
    bytes: &[u8],
) {
    body.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
    body.extend_from_slice(bytes);
}

/// Returns the next part of `rest`, read by its length, and moves `rest` past it.
fn parted<'a>(rest: &mut &'a [u8]) -> Result<&'a [u8], String> {
    let cut = "a message ends inside one of its parts";
    let (length, after) = rest
        .split_first_chunk::<8>()
        .ok_or(cut)?;
    let length = usize::try_from(u64::from_le_bytes(*length)).map_err(|_| cut)?;
    let (part, after) = after
        .split_at_checked(length)
        .ok_or(cut)?;
    *rest = after;
    Ok(part)
}
