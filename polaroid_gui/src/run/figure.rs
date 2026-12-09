//! A figure of a gallery on its way to a file, and the pace of a gallery that plays.

use std::thread;

use iced::futures::channel::mpsc::{self, UnboundedReceiver};
use polaroid_core::FrameId;
use rfd::AsyncFileDialog;

use crate::Message;
use crate::editor::PACE;

/// Asks the system's dialog where the figure `name` goes and writes `bytes` there: why they
/// could not be written, and nothing where a person named no file.
pub(super) async fn saved((name, bytes): (String, Vec<u8>)) -> Result<(), String> {
    let asked = AsyncFileDialog::new()
        .set_file_name(name)
        .save_file();
    match asked.await {
        Some(file) => file
            .write(&bytes)
            .await
            .map_err(|e| format!("the figure was not written: {e}")),
        None => Ok(()),
    }
}

/// Returns what says, once a figure was shown for its time, which gallery showed which row.
pub(super) fn stepped((frame, row): &(FrameId, usize)) -> UnboundedReceiver<Message> {
    let (send, stepped) = mpsc::unbounded();
    let step = Message::Stepped(frame.clone(), *row);
    thread::spawn(move || {
        thread::sleep(PACE);
        // a gallery that was stopped or moved meanwhile has no one to tell
        send.unbounded_send(step)
            .ok();
    });
    stepped
}
