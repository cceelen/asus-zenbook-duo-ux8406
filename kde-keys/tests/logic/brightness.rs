//! The lower screen has the brightness of the upper screen.

use asus_ux8406_kde_common::brightness::Panel;
use asus_ux8406_kde_common::output::Event;
use mockall::predicate::eq;

use crate::{LOWER, MockKwin, UPPER, both, journal, keys, state};

const fn on(level: u32) -> Panel {
    Panel {
        enabled: true,
        level: Some(level),
    }
}

/// KWin with these panels. It takes no request.
fn kwin(upper: Option<Panel>, lower: Option<Panel>) -> MockKwin {
    let mut kwin = MockKwin::new();

    kwin.expect_state()
        .returning(|| state(&[UPPER, LOWER], both()));
    kwin.expect_panel().with(eq(UPPER)).return_const(upper);
    kwin.expect_panel().with(eq(LOWER)).return_const(lower);
    kwin
}

/// KWin with these panels, which takes this level for the lower one, one time.
fn taking(upper: u32, lower: u32, level: u32, number: Option<u64>) -> MockKwin {
    let mut kwin = kwin(Some(on(upper)), Some(on(lower)));

    kwin.expect_set_brightness()
        .with(eq(LOWER), eq(level))
        .once()
        .return_const(number);
    kwin
}

fn changed() -> Vec<Event> {
    vec![Event::Changed]
}

#[test]
fn a_difference_at_the_start_is_corrected() {
    keys().follow_brightness(&mut taking(3000, 5000, 3000, Some(1)));
    assert_eq!(journal::take(), ["eDP-2: brightness 3000, as eDP-1"]);
}

#[rstest::rstest]
#[case::the_upper_screen_changed(3000, 5000)]
#[case::the_lower_screen_alone_changed(5000, 8000)]
fn a_difference_after_a_change_is_corrected(#[case] upper: u32, #[case] lower: u32) {
    keys().on_outputs(&mut taking(upper, lower, upper, Some(1)), changed());
}

#[test]
fn a_change_counts_also_before_another_answer_in_the_batch() {
    keys().on_outputs(
        &mut taking(3000, 5000, 3000, Some(1)),
        vec![Event::Changed, Event::Applied(7)],
    );
}

#[test]
fn a_batch_of_changes_gives_one_request() {
    keys().on_outputs(
        &mut taking(3000, 5000, 3000, Some(1)),
        vec![Event::Changed, Event::Changed],
    );
}

#[rstest::rstest]
#[case::equal(Some(on(5000)), Some(on(5000)))]
#[case::no_lower_screen(Some(on(3000)), None)]
#[case::no_upper_screen(None, Some(on(5000)))]
#[case::the_lower_screen_is_off(Some(on(3000)), Some(Panel { enabled: false, level: Some(5000) }))]
#[case::no_capability(Some(on(3000)), Some(Panel { enabled: true, level: None }))]
fn nothing_is_sent(#[case] upper: Option<Panel>, #[case] lower: Option<Panel>) {
    keys().on_outputs(&mut kwin(upper, lower), changed());
}

#[test]
fn a_lower_screen_that_returns_is_corrected() {
    let mut keys = keys();

    keys.on_outputs(&mut kwin(Some(on(3000)), None), changed());
    keys.on_outputs(&mut taking(3000, 5000, 3000, Some(1)), changed());
}

#[test]
fn nothing_is_sent_while_kwin_has_not_answered() {
    let mut keys = keys();

    keys.on_outputs(&mut taking(2000, 5000, 2000, Some(1)), changed());
    keys.on_outputs(&mut kwin(Some(on(3000)), Some(on(5000))), changed());
}

#[test]
fn a_change_before_the_answer_is_sent_after_it() {
    let mut keys = keys();

    keys.on_outputs(&mut taking(2000, 5000, 2000, Some(1)), changed());
    keys.on_outputs(&mut kwin(Some(on(3000)), Some(on(5000))), changed());
    keys.on_outputs(
        &mut taking(3000, 2000, 3000, Some(2)),
        vec![Event::Applied(1)],
    );
}

#[test]
fn a_refusal_is_no_reason_to_send_again() {
    let mut keys = keys();

    keys.on_outputs(&mut taking(2000, 5000, 2000, Some(1)), changed());
    keys.on_outputs(
        &mut kwin(Some(on(2000)), Some(on(5000))),
        vec![Event::Failed(1, "no".to_owned())],
    );
    assert_eq!(
        journal::take(),
        [
            "eDP-2: brightness 2000, as eDP-1",
            "KWin did not take the brightness: no"
        ]
    );
    // The next change of the outputs is the next try.
    keys.on_outputs(&mut taking(2000, 5000, 2000, Some(2)), changed());
}

#[test]
fn a_kwin_that_cannot_set_it_is_asked_at_the_next_change() {
    let mut keys = keys();

    keys.on_outputs(&mut taking(2000, 5000, 2000, None), changed());
    keys.on_outputs(&mut taking(2000, 5000, 2000, None), changed());
    assert_eq!(journal::take(), Vec::<String>::new());
}

#[test]
fn the_answer_to_another_configuration_changes_nothing() {
    let mut keys = keys();

    keys.on_outputs(&mut taking(2000, 5000, 2000, Some(1)), changed());
    keys.on_outputs(
        &mut kwin(Some(on(3000)), Some(on(5000))),
        vec![Event::Applied(7)],
    );
    keys.on_outputs(&mut kwin(Some(on(3000)), Some(on(5000))), changed());
}
