//! The key right of F12: the lower screen off and on again.

use asus_ux8406_kde_common::geometry::{Monitor, State};
use asus_ux8406_kde_common::output::Event;
use asus_ux8406_kde_keys::service::Command;

use crate::{LOWER, MockKwin, UPPER, both, journal, keys, monitor, state};

/// KWin in this state, which takes this layout, one time.
fn taking(before: State, layout: Vec<Monitor>, number: u64) -> MockKwin {
    let mut kwin = MockKwin::new();

    kwin.expect_state().return_const(before);
    kwin.expect_apply()
        .withf(move |given| given == layout.as_slice())
        .once()
        .return_const(number);
    kwin
}

fn on() -> State {
    state(&[UPPER, LOWER], both())
}

fn off() -> State {
    state(&[UPPER, LOWER], vec![monitor(UPPER, 0)])
}

/// The layout from before the key: not the one that the program makes.
fn right() -> Vec<Monitor> {
    vec![
        monitor(UPPER, 0),
        Monitor {
            x: 2304,
            ..monitor(LOWER, 0)
        },
    ]
}

#[test]
fn the_layout_from_before_comes_back() {
    let mut keys = keys();

    keys.on_command(
        &mut taking(state(&[UPPER, LOWER], right()), vec![monitor(UPPER, 0)], 1),
        Command::Toggle,
    );
    keys.on_outputs(&mut MockKwin::new(), vec![Event::Applied(1)]);
    keys.on_command(&mut taking(off(), right(), 2), Command::Toggle);
}

#[test]
fn without_a_remembered_layout_the_lower_screen_goes_below() {
    keys().on_command(&mut taking(off(), both(), 1), Command::Toggle);
}

#[test]
fn with_the_keyboard_on_the_lower_screen_the_key_does_nothing() {
    let mut kwin = MockKwin::new();

    kwin.expect_state()
        .return_const(state(&[UPPER], vec![monitor(UPPER, 0)]));
    keys().on_command(&mut kwin, Command::Toggle);
    assert_eq!(
        journal::take(),
        ["the lower screen is not connected or not by itself: nothing to do"]
    );
}

#[test]
fn a_layout_that_kwin_refuses_is_not_remembered() {
    let mut keys = keys();

    keys.on_command(
        &mut taking(state(&[UPPER, LOWER], right()), vec![monitor(UPPER, 0)], 1),
        Command::Toggle,
    );
    keys.on_outputs(
        &mut MockKwin::new(),
        vec![Event::Failed(1, "outputs overlap".to_owned())],
    );
    assert_eq!(
        journal::take(),
        ["KWin did not take the layout: outputs overlap"]
    );
    keys.on_command(&mut taking(off(), both(), 2), Command::Toggle);
}

#[test]
fn the_answer_to_another_configuration_is_not_taken_for_this_one() {
    let mut keys = keys();

    keys.on_command(
        &mut taking(on(), vec![monitor(UPPER, 0)], 1),
        Command::Toggle,
    );
    keys.on_outputs(
        &mut MockKwin::new(),
        vec![Event::Failed(7, "no".to_owned()), Event::Applied(1)],
    );
    keys.on_command(&mut taking(off(), both(), 2), Command::Toggle);
}
