//! The program from its start to its end. What it logs is read after its end.

use asus_ux8406_kde_fakes::{Bus, Style};

use crate::{Session, panels};

/// What the program logs up to its end at SIGTERM.
fn log(session: &Session) -> Vec<String> {
    let (status, log) = session.start().stop();

    assert!(status.success(), "{status:?} {log:?}");
    log
}

#[test]
fn a_call_reaches_the_program() {
    let session = Session::new(panels(), None);
    let program = session.start();

    // The command is in the queue of the program before the answer to the
    // call, and thus before the signal.
    session.call("Toggle", &()).expect("call");

    let (_, log) = program.stop();

    assert!(log.contains(&"rotation off (Toggle)".to_owned()), "{log:?}");
}

#[test]
fn without_the_signals_it_starts_without_the_shortcut() {
    let log = log(&Session::on(
        Bus::with_match_rules(2),
        Style::Registry,
        panels(),
        None,
    ));

    assert!(
        log.iter().any(|line| line.contains("no global shortcut: ")),
        "{log:?}"
    );
}
