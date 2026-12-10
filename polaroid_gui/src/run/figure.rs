//! A figure of a gallery on its way to a file, and the pace of a gallery that plays.

use std::thread;

use iced::Task;
use iced::futures::channel::mpsc::{self, UnboundedReceiver};
use iced::widget::image::allocate;
use polaroid_core::FrameId;
use polaroid_work::{self as work, Answer};
use rfd::AsyncFileDialog;

use crate::editor::PACE;
use crate::{Message, Picture};

/// Returns what loads the pixels of the picture a worker `drew` into the window and then tells
/// the editor of both, or nothing where it has no pixels. A picture that is told at once is
/// drawn a frame or more after it is shown, as iced loads it meanwhile, and nothing is drawn
/// in its place until then.
pub(super) fn loading(drew: &work::Picture) -> Option<Task<Message>> {
    let bytes = drew
        .bytes
        .as_ref()
        .ok()?;
    let Ok(Picture::Pixels(pixels, tall)) = Picture::of(bytes) else {
        return None;
    };
    let drew = drew.clone();
    let loaded = allocate(pixels.clone()).map(move |held| match held {
        Ok(held) => {
            let picture = Picture::Pixels(pixels.clone(), tall);
            Message::Drawn(Box::new(drew.clone()), (picture, held))
        }
        // what the window cannot load is told as it came
        Err(_) => Message::Told(Ok(Answer::Picture(drew.clone()))),
    });
    Some(loaded)
}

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
