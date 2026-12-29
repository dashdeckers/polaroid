//! The workers of the window: started with the file open in them, asked, and listened to.

use std::{mem, thread};

use iced::Task;
use iced::futures::channel::mpsc::{self, UnboundedReceiver};
use polaroid_work::{Answers, Ask, Child};

use super::{Event, Window};
use crate::Message;

impl Window {
    /// Checks whether the worker of this `number` is one of those kept.
    pub(super) fn keeps(
        &self,
        number: u64,
    ) -> bool {
        self.workers
            .iter()
            .any(|(kept, _)| *kept == number)
    }

    /// Starts one more worker with the file open in it, and returns its answers.
    fn start(&mut self) -> Task<Event> {
        self.started += 1;
        match Child::start(&self.program) {
            Ok((worker, answers)) => {
                worker.ask(self.editor.opens());
                self.workers
                    .push((self.started, worker));
                Task::stream(told(self.started, answers))
            }
            // one that cannot be started is lost
            Err(why) => {
                self.editor
                    .update(Message::Told(Err(why)));
                Task::none()
            }
        }
    }

    /// Starts a worker in place of each that is missing, tells a runner that stays where the file
    /// lies, and hands each of `asks` to its worker: a check to a new one where another is out,
    /// whose worker is ended.
    pub(super) fn hand(
        &mut self,
        asks: Vec<Ask>,
    ) -> Task<Event> {
        let (opened, asks): (Vec<Ask>, Vec<Ask>) = asks
            .into_iter()
            .partition(|ask| matches!(ask, Ask::Open { .. }));
        let mut begun = Vec::new();
        // a file opened anew is checked by a new worker, and a runner that holds rows of it stays
        if !opened.is_empty() {
            let runner = self
                .workers
                .drain(..)
                .nth(1)
                .filter(|_| self.editor.holds())
                .inspect(|(_, worker)| worker.ask(self.editor.opens()));
            begun.push(self.start());
            self.workers
                .extend(runner);
            self.is_checking = false;
        }
        begun.extend((self.workers.len()..2).map(|_| self.start()));
        for ask in asks {
            // a check never waits for a Run: all that is of a collect is the second worker's
            let to = match ask {
                Ask::Check { .. } => 0,
                _ => 1,
            };
            if to == 0 && mem::replace(&mut self.is_checking, true) {
                begun.push(self.start());
                // the new one is the last and takes the place, if it could be started
                if self.workers.len() > 2 {
                    self.workers
                        .swap_remove(0);
                }
            }
            if let Some((_, worker)) = self.workers.get(to) {
                worker.ask(ask);
            }
        }
        Task::batch(begun)
    }
}

/// Returns the answers of the worker of this `number` as events, read on a thread until they end.
fn told(
    number: u64,
    answers: Answers,
) -> UnboundedReceiver<Event> {
    let (send, told) = mpsc::unbounded();
    thread::spawn(move || {
        let ended = Err("the worker has ended".to_owned());
        // a window that is closed takes no more of them, and the first refused is the last sent
        answers
            .chain([ended])
            .map(|told| Event::Told(number, told))
            .all(|event| {
                send.unbounded_send(event)
                    .is_ok()
            });
    });
    told
}
