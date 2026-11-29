//! The program's way to KWin and to its input devices, against the fakes.
//! Each call waits for its answer: nothing here waits for a time.

mod input;
#[path = "../logic/journal.rs"]
mod journal;
mod outputs;
