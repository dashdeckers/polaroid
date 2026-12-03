//! A worker served over a pair of streams: the body of a worker's process.

use std::io::{Read, Write};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread;

use crate::answer::Answer;
use crate::ask::Ask;
use crate::wire::{receive, send};
use crate::worker::Worker;

/// Serves the questions read from `asks` until they end; rows are answered while a collect runs.
pub fn serve(
    mut worker: Worker,
    mut asks: impl Read + Send + 'static,
    answers: impl Write + Send + 'static,
) -> Result<(), String> {
    let answers = Arc::new(Mutex::new(answers));
    let (reader, told) = (
        worker
            .reader
            .clone(),
        Arc::clone(&answers),
    );
    let (queue, queued) = mpsc::channel();
    // the worker stays on this thread, so its panic ends the process and with it the pipes
    let reading = thread::spawn(move || {
        while let Some(ask) = receive::<Ask>(&mut asks)? {
            match ask {
                Ask::Rows { frame, from, len } => tell(&told, reader.rows(frame, from, len))?,
                Ask::Copy {
                    frame,
                    rows,
                    columns,
                } => tell(&told, reader.copy(&frame, rows, &columns))?,
                ask => queue
                    .send(ask)
                    .map_err(|e| e.to_string())?,
            }
        }
        Ok(())
    });
    for ask in queued {
        let mut sent = Ok(());
        worker.answer(ask, &mut |answer| {
            if sent.is_ok() {
                sent = tell(&answers, answer);
            }
        });
        sent?;
    }
    reading
        .join()
        .map_err(|_| "the thread that reads the questions panicked")?
}

/// Writes `answer` whole, so that the answers of two threads never mix.
fn tell(
    answers: &Mutex<impl Write>,
    mut answer: Answer,
) -> Result<(), String> {
    let mut answers = answers
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    send(&mut *answers, &mut answer)?;
    answers
        .flush()
        .map_err(|e| format!("an answer could not be sent: {e}"))
}
