//! The wire between a window and a worker: a length, a head in JSON, then rows in Arrow or the
//! bytes of a picture.

use std::io::{Cursor, ErrorKind, Read, Write};
use std::mem;

use polars::prelude::{DataFrame, IpcReader, IpcWriter, SerReader, SerWriter};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::answer::{Answer, Picture};
use crate::ask::Ask;

/// A message of the wire: its head travels as JSON, and after it what it carries: rows as
/// Arrow, bytes as they are.
pub trait Message: Serialize + DeserializeOwned {
    /// Returns the rows the message carries beside its head, if it is one that carries rows.
    fn rows(&mut self) -> Option<&mut DataFrame> {
        None
    }

    /// Returns the bytes the message carries beside its head, if it is one that carries bytes.
    fn bytes(&mut self) -> Option<&mut Vec<u8>> {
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

    fn bytes(&mut self) -> Option<&mut Vec<u8>> {
        match self {
            Answer::Picture(Picture { bytes, .. }) => bytes.as_mut().ok(),
            _ => None,
        }
    }
}

/// Writes `message`: the length of the rest, then its head and what it carries, each after
/// its length.
pub fn send(
    out: &mut impl Write,
    message: &mut impl Message,
) -> Result<(), String> {
    let mut body = Vec::new();
    // JSON writes a byte as a number, three times its size, so bytes are out of the head
    let bytes = message
        .bytes()
        .map(mem::take);
    let head = serde_json::to_vec(message).map_err(|e| format!("a message is no JSON: {e}"))?;
    part(&mut body, &head);
    if let Some(rows) = message.rows() {
        let mut arrow = Vec::new();
        // as one chunk: a file of Arrow takes one dictionary a column, and each chunk has its own
        IpcWriter::new(&mut arrow)
            .finish(rows.rechunk_mut())
            .map_err(|e| format!("rows could not be written as Arrow: {e}"))?;
        part(&mut body, &arrow);
    }
    if let Some((carried, bytes)) = message
        .bytes()
        .zip(bytes)
    {
        part(&mut body, &bytes);
        *carried = bytes;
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
    let mut carried = |what: &str| match rest.is_empty() {
        true => Err(format!("a message that carries {what} came without them")),
        false => parted(&mut rest),
    };
    if let Some(rows) = message.rows() {
        *rows = IpcReader::new(Cursor::new(carried("rows")?))
            .finish()
            .map_err(|e| format!("rows could not be read as Arrow: {e}"))?;
    }
    if let Some(bytes) = message.bytes() {
        *bytes = carried("bytes")?.to_vec();
    }
    match rest.is_empty() {
        true => Ok(Some(message)),
        false => Err("more came with a message than it carries".to_owned()),
    }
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
