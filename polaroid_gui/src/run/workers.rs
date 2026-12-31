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
            Err(why) => Task::done(Event::Editor(Message::Told(Err(why)))),
        }
    }

    /// Starts a worker in place of each that is missing: the one that checks, the one that runs.
    pub(super) fn fill(&mut self) -> Task<Event> {
        Task::batch((self.workers.len()..2).map(|_| self.start()))
    }

    /// Hands `ask` to its worker, which is started if it is missing. A file opened anew is checked
    /// by a new worker, and a runner that holds rows of it stays and is told where it lies. A check
    /// goes to a new worker where another is out, whose worker is ended.
    pub(super) fn hand(
        &mut self,
        ask: Ask,
    ) -> Task<Event> {
        if let Ask::Open { .. } = ask {
            let runner = self
                .workers
                .drain(..)
                .nth(1)
                .filter(|_| self.editor.holds())
                .inspect(|(_, worker)| worker.ask(ask));
            let checker = self.start();
            self.workers
                .extend(runner);
            self.is_checking = false;
            return Task::batch([checker, self.fill()]);
        }
        let mut begun = vec![self.fill()];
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
