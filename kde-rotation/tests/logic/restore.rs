//! The end of the program of the session, before `restore`.

use std::time::Duration;

use asus_ux8406_kde_fakes::journal;
use asus_ux8406_kde_rotation::restore::{Running, quit};
use mockall::predicate::eq;
use rstest::rstest;

const PATIENCE: Duration = Duration::from_secs(5);

mockall::mock! {
    Program {}

    impl Running for Program {
        fn process(&self) -> Option<u32>;
        fn quit(&self, patience: Duration) -> bool;
        fn ended(&self, process: u32, patience: Duration) -> bool;
    }
}

/// The program of the session, whose end is waited for.
fn waited_for(released: bool, ended: bool) -> Vec<String> {
    let mut program = MockProgram::new();

    journal::start();
    program.expect_process().return_const(Some(7));
    program
        .expect_quit()
        .with(eq(PATIENCE))
        .once()
        .return_const(released);
    program
        .expect_ended()
        .with(eq(7), eq(PATIENCE))
        .once()
        .return_const(ended);
    quit(&program);
    journal::take()
}

#[test]
fn a_program_that_ends_is_not_said() {
    assert_eq!(waited_for(true, true), Vec::<String>::new());
}

#[rstest]
#[case::the_process(
    true,
    false,
    "the program of the session did not end within 5 s (name free: true, process gone: false)"
)]
#[case::the_name(
    false,
    true,
    "the program of the session did not end within 5 s (name free: false, process gone: true)"
)]
#[case::both(
    false,
    false,
    "the program of the session did not end within 5 s (name free: false, process gone: false)"
)]
fn a_program_that_does_not_end_is_said(
    #[case] released: bool,
    #[case] ended: bool,
    #[case] line: &str,
) {
    assert_eq!(waited_for(released, ended), [line]);
}

#[test]
fn where_no_program_runs_none_is_asked() {
    let mut program = MockProgram::new();

    program.expect_process().return_const(None);
    quit(&program);
}
