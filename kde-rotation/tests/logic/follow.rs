//! The screens follow the laptop.

use asus_ux8406_kde_common::output::Event;
use asus_ux8406_kde_common::rotation::{Control, Orientation};
use asus_ux8406_kde_rotation::rotation::SETTLE;
use asus_ux8406_kde_rotation::sensor::{Change, Report};
use asus_ux8406_kde_rotation::service::Command;
use rstest::rstest;
use std::time::Duration;

use crate::{
    BOTTOM_UP, LEFT_UP, LOWER, LOWER_TURNED, Place, Program, RIGHT_UP, UPPER, UPRIGHT, changed,
    journal, refused, report, showing, taking, turn_lower,
};

#[rstest]
#[case::left_up(Orientation::LeftUp, LEFT_UP, "turned to left-up")]
#[case::right_up(Orientation::RightUp, RIGHT_UP, "turned to right-up")]
#[case::bottom_up(Orientation::BottomUp, BOTTOM_UP, "turned to bottom-up")]
fn the_screens_follow_and_come_back(
    #[case] to: Orientation,
    #[case] turned: [Place; 2],
    #[case] line: &str,
) {
    let mut program = Program::claimed(&UPRIGHT);

    program.sensor(&UPRIGHT, to);
    program.settle(taking(&UPRIGHT, &turned, 1));
    program.outputs(showing(&turned), vec![Event::Changed, Event::Applied(1)]);
    program.sensor(&turned, Orientation::Normal);
    program.settle(taking(&turned, &UPRIGHT, 2));
    assert_eq!(journal::take(), [line, "turned to normal"]);
}

#[test]
fn from_a_side_to_upside_down() {
    let mut program = Program::held(&LEFT_UP, Orientation::LeftUp);

    program.sensor(&LEFT_UP, Orientation::BottomUp);
    program.settle(taking(&LEFT_UP, &BOTTOM_UP, 1));
}

#[test]
fn the_layout_from_before_comes_back_as_it_was() {
    let aside: [Place; 2] = [(UPPER, 0, 0, 0), (LOWER, 100, 1440, 0)];
    let mut program = Program::claimed(&aside);

    program.sensor(&aside, Orientation::LeftUp);
    program.settle(taking(&aside, &LEFT_UP, 1));
    program.outputs(showing(&LEFT_UP), vec![Event::Applied(1)]);
    program.sensor(&LEFT_UP, Orientation::Normal);
    program.settle(taking(&LEFT_UP, &aside, 2));
}

#[test]
fn a_layout_that_kwin_refuses_is_said_and_not_remembered() {
    let aside: [Place; 2] = [(UPPER, 0, 0, 0), (LOWER, 100, 1440, 0)];
    let mut program = Program::claimed(&aside);

    program.sensor(&aside, Orientation::LeftUp);
    program.settle(taking(&aside, &LEFT_UP, 1));
    program.outputs(showing(&aside), refused(1));
    assert_eq!(
        journal::take(),
        ["turned to left-up", "KWin did not take the layout: no"]
    );
    program.sensor(&LEFT_UP, Orientation::Normal);
    program.settle(taking(&LEFT_UP, &UPRIGHT, 2));
}

#[test]
fn the_answer_to_another_configuration_is_not_that_to_the_layout() {
    let mut program = Program::claimed(&UPRIGHT);

    program.sensor(&UPRIGHT, Orientation::LeftUp);
    program.settle(taking(&UPRIGHT, &LEFT_UP, 1));
    journal::clear();
    program.outputs(showing(&UPRIGHT), refused(7));
    assert_eq!(journal::take(), Vec::<String>::new());
    program.outputs(showing(&UPRIGHT), refused(1));
    assert_eq!(journal::take(), ["KWin did not take the layout: no"]);
    program.outputs(showing(&UPRIGHT), refused(1));
    assert_eq!(journal::take(), Vec::<String>::new());
}

#[test]
fn a_screen_by_itself_is_turned() {
    let one: [Place; 1] = [(UPPER, 0, 0, 0)];
    let mut program = Program::claimed(&one);

    program.sensor(&one, Orientation::BottomUp);
    program.settle(taking(&one, &[(UPPER, 0, 0, 2)], 1));
}

#[test]
fn a_saved_turned_layout_is_put_upright_at_the_start() {
    let mut program = Program::new(&LEFT_UP);

    program.sensor(&LEFT_UP, Orientation::Normal);
    program.command(showing(&LEFT_UP), Command::Sensor(Report::Claimed(true)));
    program.settle(taking(&LEFT_UP, &UPRIGHT, 1));
}

#[test]
fn an_undefined_orientation_changes_nothing() {
    let mut program = Program::claimed(&UPRIGHT);

    program.sensor(&UPRIGHT, Orientation::Undefined);
    program.settle(showing(&UPRIGHT));
}

#[test]
fn the_screens_wait_until_the_orientation_has_settled() {
    let mut program = Program::claimed(&UPRIGHT);

    program.sensor(&UPRIGHT, Orientation::LeftUp);

    let due = program.seen.now.get() + SETTLE;

    program.pass(SETTLE.saturating_sub(Duration::from_nanos(1)));
    assert_eq!(program.tick(showing(&UPRIGHT)), Some(due));
    program.sensor(&UPRIGHT, Orientation::RightUp);

    let due = program.seen.now.get() + SETTLE;

    program.pass(Duration::from_nanos(1));
    assert_eq!(program.tick(showing(&UPRIGHT)), Some(due));
    program.pass(SETTLE);
    assert_eq!(program.tick(taking(&UPRIGHT, &RIGHT_UP, 1)), None);
}

#[test]
fn the_accelerometer_is_claimed_one_time_while_the_rotation_is_on() {
    let mut program = Program::claimed(&UPRIGHT);

    assert_eq!(program.seen.refreshed.take(), [Change::Owner]);
    assert_eq!(program.claims(), [true]);
    program.sensor(&UPRIGHT, Orientation::LeftUp);
    assert_eq!(program.claims(), []);
    program.command(showing(&UPRIGHT), Command::SetEnabled(false));
    assert_eq!(program.claims(), [false]);
    program.command(showing(&UPRIGHT), Command::SetEnabled(true));
    assert_eq!(program.claims(), [true]);
}

#[test]
fn without_a_claim_the_screens_follow_nothing() {
    let mut program = Program::claimed(&UPRIGHT);

    program.command(showing(&UPRIGHT), Command::Sensor(Report::Claimed(false)));
    program.sensor(&UPRIGHT, Orientation::LeftUp);
    program.settle(showing(&UPRIGHT));
}

#[test]
fn a_service_that_starts_again_is_claimed_again() {
    let mut program = Program::claimed(&UPRIGHT);

    program.command(
        showing(&UPRIGHT),
        report(Change::Owner, true, Orientation::RightUp),
    );
    assert_eq!(program.claims(), [true, true]);
    // The claim on the service from before is gone.
    program.settle(showing(&UPRIGHT));
    program.command(showing(&UPRIGHT), Command::Sensor(Report::Claimed(true)));
    program.settle(taking(&UPRIGHT, &RIGHT_UP, 1));
}

#[test]
fn an_accelerometer_that_goes_leaves_the_buttons() {
    let mut program = Program::claimed(&UPRIGHT);

    assert_eq!(program.status().control, Control::Switch);
    program.claims();
    program.command(
        showing(&UPRIGHT),
        report(Change::Property, false, Orientation::Undefined),
    );
    assert_eq!(program.status().control, Control::Buttons);
    assert_eq!(program.claims(), [false]);
    program.sensor(&UPRIGHT, Orientation::Normal);
    assert_eq!(program.status().control, Control::Switch);
    assert_eq!(program.claims(), [true]);
}

#[test]
fn without_a_built_in_screen_there_is_no_control() {
    let mut program = Program::claimed(&[("DP-1", 0, 0, 0)]);

    assert_eq!(program.status().control, Control::None);
    program.outputs(showing(&UPRIGHT), changed());
    assert_eq!(program.status().control, Control::Switch);
}

#[test]
fn after_quit_the_screens_follow_no_more() {
    let mut program = Program::claimed(&UPRIGHT);

    program.sensor(&UPRIGHT, Orientation::LeftUp);
    program.command(showing(&UPRIGHT), Command::Quit);
    program.settle(showing(&UPRIGHT));
}

/// The lower screen was turned by hand. KWin shows it already, and its answer
/// comes later: the buttons still have the orientation from before.
fn turned_by_hand() -> Program {
    let mut program = Program::new(&UPRIGHT);

    program.command(taking(&UPRIGHT, &LOWER_TURNED, 1), turn_lower());
    program
}

#[test]
fn the_buttons_do_not_undo_a_turn_by_hand() {
    turned_by_hand().settle(showing(&LOWER_TURNED));
}

#[test]
fn the_buttons_do_not_undo_a_turn_by_hand_after_quit() {
    let mut program = turned_by_hand();

    program.command(showing(&LOWER_TURNED), Command::Quit);
    program.settle(showing(&LOWER_TURNED));
}

#[test]
fn the_first_orientation_of_the_screens_is_that_of_the_buttons() {
    let mut program = Program::new(&LEFT_UP);

    // Without this, the screens would go upright.
    program.settle(showing(&LEFT_UP));
    assert!(program.status().clockwise);
    assert!(!program.status().counterclockwise);
}
