//! KWin's own auto-rotate is off on the built-in screens, and the policy
//! from before is kept.

use asus_ux8406_kde_common::output::{Event, Policy};
use asus_ux8406_kde_rotation::config::{self, Config};
use asus_ux8406_kde_rotation::service::Command;

use crate::{LOWER, MockKwin, Program, UPPER, UPRIGHT, changed, journal, refused, state};

/// KWin with these policies, which takes `never` for these screens, one time.
fn setting(policies: &[(&str, Policy)], never: &[&str], number: Option<u64>) -> MockKwin {
    let mut kwin = with(policies);
    let wanted: Vec<_> = never
        .iter()
        .map(|name| ((*name).to_owned(), Policy::Never))
        .collect();

    kwin.expect_set_policies()
        .withf(move |policies| policies == wanted)
        .once()
        .return_const(number);
    kwin
}

/// KWin with these policies. It takes no request.
fn with(policies: &[(&str, Policy)]) -> MockKwin {
    let mut kwin = MockKwin::new();
    let policies: Vec<_> = policies
        .iter()
        .map(|(name, policy)| ((*name).to_owned(), *policy))
        .collect();

    kwin.expect_state().return_const(state(&UPRIGHT));
    kwin.expect_policies().return_const(policies);
    kwin
}

const TABLET: Policy = Policy::InTabletMode;

#[test]
fn at_the_start_kwin_turns_no_built_in_screen() {
    let program = Program::start(
        setting(
            &[(UPPER, TABLET), (LOWER, Policy::Never)],
            &[UPPER],
            Some(1),
        ),
        Config::default(),
    );

    assert_eq!(
        journal::take(),
        ["eDP-1: KWin's auto-rotate in-tablet-mode is now never"]
    );
    assert_eq!(
        program.saved()[0].policies,
        [(UPPER.to_owned(), "in-tablet-mode".to_owned())].into()
    );
}

#[test]
fn a_policy_that_the_user_sets_is_kept_and_set_back() {
    let mut program = Program::new(&UPRIGHT);

    program.outputs(
        setting(&[(LOWER, Policy::Always)], &[LOWER], Some(1)),
        changed(),
    );
    assert_eq!(program.saved()[0].policies[LOWER], "always");
}

#[test]
fn after_quit_no_policy_is_set() {
    let mut program = Program::new(&UPRIGHT);

    program.command(with(&[]), Command::Quit);
    program.outputs(with(&[(UPPER, TABLET)]), changed());
    assert_eq!(program.saved(), []);
}

#[test]
fn a_policy_that_kwin_refuses_is_said_one_time() {
    let mut program = Program::start(
        setting(&[(UPPER, TABLET)], &[UPPER], Some(1)),
        Config::default(),
    );

    journal::clear();
    program.outputs(with(&[]), refused(2));
    assert_eq!(journal::take(), Vec::<String>::new());
    program.outputs(with(&[]), refused(1));
    program.outputs(with(&[]), refused(1));
    assert_eq!(journal::take(), ["KWin did not take the policy never: no"]);
}

#[test]
fn a_policy_that_kwin_takes_is_not_said() {
    let mut program = Program::start(
        setting(&[(UPPER, TABLET)], &[UPPER], Some(1)),
        Config::default(),
    );

    journal::clear();
    program.outputs(with(&[]), vec![Event::Applied(1)]);
    program.outputs(with(&[]), refused(1));
    assert_eq!(journal::take(), Vec::<String>::new());
}

#[test]
fn a_kwin_without_the_setting_gives_no_answer_to_wait_for() {
    let mut program = Program::start(
        setting(&[(UPPER, TABLET)], &[UPPER], None),
        Config::default(),
    );

    journal::clear();
    program.outputs(with(&[]), refused(0));
    assert_eq!(journal::take(), Vec::<String>::new());
}

#[test]
fn a_configuration_that_cannot_be_kept_is_said() {
    let mut desktop = crate::MockDesktop::new();

    journal::start();
    desktop.expect_publish().return_const(());
    desktop.expect_refresh().return_const(());
    desktop.expect_now().return_const(std::time::Instant::now());
    desktop
        .expect_save()
        .once()
        .returning(|_| Err(config::Error::NoDirectory));
    asus_ux8406_kde_rotation::rotation::Rotation::new(
        &mut setting(&[(UPPER, TABLET)], &[UPPER], Some(1)),
        desktop,
        Config::default(),
        std::sync::Arc::default(),
    );
    assert_eq!(journal::take()[1], config::Error::NoDirectory.to_string());
}
