//! What the program logs. Each test has a thread and a journal of its own.

use std::cell::RefCell;
use std::sync::Once;

use log::{LevelFilter, Log, Metadata, Record};

thread_local! {
    static LINES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

struct Journal;

impl Log for Journal {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.target().starts_with("asus_ux8406")
    }

    fn log(&self, record: &Record<'_>) {
        if self.enabled(record.metadata()) {
            LINES.with_borrow_mut(|lines| lines.push(record.args().to_string()));
        }
    }

    fn flush(&self) {}
}

/// Write down what this test logs from now on.
///
/// # Panics
///
/// If the test has another logger.
pub fn start() {
    static START: Once = Once::new();

    START.call_once(|| {
        log::set_logger(&Journal).expect("the only logger");
        log::set_max_level(LevelFilter::Trace);
    });
}

/// What this test logged since the last call.
#[must_use]
pub fn take() -> Vec<String> {
    LINES.take()
}

/// Forget what this test logged so far.
pub fn clear() {
    drop(take());
}
