//! `plasma-builtin-screen-rotation restore`: KWin's own policies back, before
//! the package is removed.

use asus_ux8406_kde_fakes::{Program, Style, program};
use asus_ux8406_kde_rotation::restore::Running;

use crate::{LOWER, PROGRAM, Session, UPPER, panels};

fn restore(session: &Session) -> (Option<i32>, Vec<String>) {
    let (status, log) = Program::start(session.command(&["restore"])).end();

    (status.code(), log)
}

/// The program has the policies `never` at its start, and sets none.
#[test]
fn restore_ends_the_program_and_gives_the_policies_back() {
    let mut outputs = panels();

    for output in &mut outputs {
        output.policy = 0;
    }

    let session = Session::new(outputs, Some("normal"));

    std::fs::write(
        session.file(),
        "[policies]\neDP-1 = \"in-tablet-mode\"\neDP-2 = \"always\"\n",
    )
    .expect("configuration");

    let program = session.start();
    let (code, log) = restore(&session);

    assert_eq!(code, Some(0), "{log:?}");
    // No program has the name any more, and `restore` waited for its process.
    assert_eq!(session.bus.connect().process(), None);
    assert!(
        !log.iter().any(|line| line.contains("did not end within")),
        "{log:?}"
    );
    assert!(program.stop().0.success());
    assert_eq!(session.compositor.output(UPPER).policy, 1);
    assert_eq!(session.compositor.output(LOWER).policy, 2);
    assert!(!session.config().contains("eDP"), "{}", session.config());
}

#[test]
fn a_screen_that_is_not_connected_keeps_its_saved_policy() {
    let session = Session::new(vec![crate::panels().remove(0)], Some("normal"));

    std::fs::write(
        session.file(),
        "[policies]\neDP-1 = \"always\"\neDP-2 = \"in-tablet-mode\"\nDP-9 = \"nonsense\"\n",
    )
    .expect("configuration");

    let (code, _) = restore(&session);

    assert_eq!(code, Some(0));
    assert_eq!(session.compositor.output(UPPER).policy, 2);
    assert!(session.config().contains("eDP-2 = \"in-tablet-mode\""));
}

#[test]
fn without_a_session_bus_restore_still_gives_the_policies_back() {
    let session = Session::new(panels(), None);
    let mut command = program::command(PROGRAM, Some(&session.compositor), None);

    std::fs::write(session.file(), "[policies]\neDP-1 = \"always\"\n").expect("configuration");
    command
        .env("XDG_CONFIG_HOME", session.config.path())
        .arg("restore");

    let (status, log) = Program::start(command).end();

    assert!(status.success(), "{log:?}");
    assert_eq!(session.compositor.output(UPPER).policy, 2);
}

#[test]
fn a_refusal_of_kwin_is_an_error() {
    let session = Session::new(panels(), None);

    std::fs::write(session.file(), "[policies]\neDP-1 = \"always\"\n").expect("configuration");
    session.compositor.refuse_next("no");

    let (code, log) = restore(&session);

    assert_eq!(code, Some(1));
    assert!(
        log.iter()
            .any(|line| line.contains("KWin did not take the policies: no")),
        "{log:?}"
    );
    assert!(session.config().contains("always"));
}

#[test]
fn kwin_that_ends_meanwhile_is_an_error() {
    let session = Session::new(panels(), None);

    std::fs::write(session.file(), "[policies]\neDP-1 = \"always\"\n").expect("configuration");
    session.compositor.stop_on_next_apply();

    let (code, log) = restore(&session);

    assert_eq!(code, Some(1));
    assert!(log.iter().any(|line| line.contains("Wayland")), "{log:?}");
}

#[test]
fn an_old_kwin_has_nothing_to_restore() {
    let session = Session::of_style(Style::Old, panels(), None);

    std::fs::write(session.file(), "[policies]\neDP-1 = \"always\"\n").expect("configuration");

    let (code, _) = restore(&session);

    assert_eq!(code, Some(0));
    assert_eq!(session.compositor.requests(), Vec::<String>::new());
}

#[test]
fn a_configuration_that_is_not_one_stops_restore() {
    let session = Session::new(panels(), None);

    std::fs::write(session.file(), "policies = 3\n").expect("configuration");

    let (code, log) = restore(&session);

    assert_eq!(code, Some(1));
    assert!(
        log.iter()
            .any(|line| line.contains("plasma-builtin-screen-rotation.toml")),
        "{log:?}"
    );
}

#[test]
fn restore_needs_kwin() {
    let session = Session::new(panels(), None);
    let mut command = program::command(PROGRAM, None, Some(&session.bus));

    command
        .env("XDG_CONFIG_HOME", session.config.path())
        .arg("restore");

    let (status, log) = Program::start(command).end();

    assert_eq!(status.code(), Some(1));
    assert!(
        log.iter().any(|line| line.contains("no Wayland session")),
        "{log:?}"
    );
}

#[test]
fn a_configuration_that_cannot_be_written_stops_restore() {
    use std::os::unix::fs::PermissionsExt;

    let session = Session::new(panels(), None);

    std::fs::write(session.file(), "[policies]\neDP-1 = \"always\"\n").expect("configuration");
    std::fs::set_permissions(
        session.config.path(),
        std::fs::Permissions::from_mode(0o555),
    )
    .expect("read only");

    let (code, log) = restore(&session);

    std::fs::set_permissions(
        session.config.path(),
        std::fs::Permissions::from_mode(0o755),
    )
    .expect("writable");
    assert_eq!(code, Some(1));
    assert!(
        log.iter()
            .any(|line| line.contains("plasma-builtin-screen-rotation.toml: ")),
        "{log:?}"
    );
    // KWin has the policy back all the same.
    assert_eq!(session.compositor.output(UPPER).policy, 2);
}
