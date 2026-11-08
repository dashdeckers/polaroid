//! The core's tests: each pins one rule of the handbook, and its name is that rule.

mod document;
mod fault;
mod id;

/// Every text of up to four letters drawn from those that ids and pointers treat apart.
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
