//! The program from its start to its end.

use assert_fs::TempDir;
use assert_fs::prelude::*;
use asus_ux8406_kde_fakes::{Output, Program, program};

use crate::{PROGRAM, Session, UPPER, panels, touch};

#[test]
fn it_takes_the_key_until_the_session_ends() {
    let session = Session::new(vec![Output::panel(UPPER, 0, 0)], Some(touch()));
    let program = session.start();

    assert_eq!(session.input().output_name("event10"), UPPER);
    // The command is in the queue of the program before the answer to the
    // press, and thus before the signal.
    session.press();

    let (status, log) = program.stop();

    assert!(status.success());
    assert!(
        log.iter().any(|line| line.contains("nothing to do")),
        "{log:?}"
    );
}

#[test]
fn a_difference_at_the_start_is_corrected() {
    let mut outputs = panels();

    outputs[1].brightness = 8000;

    let session = Session::new(outputs, Some(touch()));
    let (_, log) = session.start().stop();

    assert!(
        log.contains(&"eDP-2: brightness 5000, as eDP-1".to_owned()),
        "{log:?}"
    );
}

#[test]
fn it_ends_with_kwin() {
    let session = Session::new(panels(), Some(touch()));
    let program = session.start();

    session.compositor.kick();

    let (status, log) = program.end();

    assert_eq!(status.code(), Some(1));
    assert!(log.iter().any(|line| line.contains("Wayland")), "{log:?}");
}

#[test]
fn without_the_list_of_controllers_it_goes_on() {
    let root = TempDir::new().expect("directory");

    root.child("class/dmi/id/product_name")
        .write_str("ASUS Zenbook Duo UX8406CA_UX8406CA\n")
        .expect("product name");

    let mut command = program::command(PROGRAM, None, None);

    command.arg("--root").arg(root.path());

    let (_, log) = Program::start(command).end();

    assert!(log[0].contains("touch controllers: "), "{log:?}");
    assert!(log[1].contains("no Wayland session"), "{log:?}");
}
