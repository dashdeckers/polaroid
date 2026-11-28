//! The core's tests: each one pins a rule of the handbook, and its name says the rule.

mod block;
mod blocks;
mod check;
mod document;
mod enabled;
mod fault;
mod id;
mod kernels;
mod names;
mod pipeline;
mod registry;
mod schema;

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Returns every text of up to four letters, drawn from those that ids and pointers treat apart.
fn texts() -> impl Iterator<Item = String> {
    const LETTERS: [char; 7] = [
        'a', '/', '~', '0', '1', ' ', 'é',
    ];
    (0..2801usize).map(|mut n| {
        let mut text = String::new();
        while n > 0 {
            n -= 1;
            text.push(LETTERS[n % LETTERS.len()]);
            n /= LETTERS.len();
        }
        text
    })
}

/// Returns a new path in the temporary directory, a different one on every call.
fn temporary() -> PathBuf {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let call = CALLS.fetch_add(1, Ordering::Relaxed);
    let file = format!("polaroid-core-{}-{call}.json", std::process::id());
    std::env::temp_dir().join(file)
}
