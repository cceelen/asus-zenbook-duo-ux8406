//! The two buttons turn all screens, where no sensor gives the orientation.

use asus_ux8406_kde_common::output::Event;
use asus_ux8406_kde_common::rotation::{Control, Direction};
use asus_ux8406_kde_rotation::service::Command;

use crate::{
    LEFT_UP, LOWER_TURNED, Program, RIGHT_UP, UPRIGHT, journal, refused, showing, taking,
    turn_lower,
};

const CLOCKWISE: Command = Command::Turn(Direction::Clockwise);
const COUNTERCLOCKWISE: Command = Command::Turn(Direction::Counterclockwise);

/// Whether the screens can be turned clockwise, and counterclockwise.
fn buttons(program: &Program) -> (bool, bool) {
    let status = program.status();

    assert_eq!(status.control, Control::Buttons);
    (status.clockwise, status.counterclockwise)
}

#[test]
fn the_buttons_turn_the_screens_to_both_sides_and_not_further() {
    let mut program = Program::new(&UPRIGHT);

    assert_eq!(buttons(&program), (true, true));
    program.command(taking(&UPRIGHT, &RIGHT_UP, 1), CLOCKWISE);
    assert_eq!(buttons(&program), (false, true));
    program.command(showing(&RIGHT_UP), CLOCKWISE);
    program.command(taking(&RIGHT_UP, &UPRIGHT, 2), COUNTERCLOCKWISE);
    program.command(taking(&UPRIGHT, &LEFT_UP, 3), COUNTERCLOCKWISE);
    assert_eq!(buttons(&program), (true, false));
    program.command(showing(&LEFT_UP), COUNTERCLOCKWISE);
    assert!(program.enabled());
}

#[test]
fn the_answer_to_a_turn_of_all_screens_leaves_the_buttons() {
    let mut program = Program::new(&UPRIGHT);

    program.command(taking(&UPRIGHT, &RIGHT_UP, 1), CLOCKWISE);
    program.outputs(showing(&RIGHT_UP), vec![Event::Applied(1)]);
    assert_eq!(buttons(&program), (false, true));
}

#[test]
fn with_a_sensor_the_buttons_do_nothing() {
    let mut program = Program::claimed(&UPRIGHT);

    program.command(showing(&UPRIGHT), CLOCKWISE);
    program.settle(showing(&UPRIGHT));
}

#[test]
fn the_buttons_end_the_hold() {
    let mut program = Program::new(&UPRIGHT);

    program.command(taking(&UPRIGHT, &LOWER_TURNED, 1), turn_lower());
    program.outputs(
        showing(&LOWER_TURNED),
        vec![Event::Changed, Event::Applied(1)],
    );
    assert!(!program.enabled());
    // The screens have no orientation together: both ways are open.
    assert_eq!(buttons(&program), (true, true));
    program.command(taking(&LOWER_TURNED, &RIGHT_UP, 2), CLOCKWISE);
    assert!(program.enabled());
    assert!(journal::take().contains(&"rotation on (Turn)".to_owned()));
}

/// One screen turned by hand is the orientation of all screens there are.
#[test]
fn the_buttons_go_on_from_the_orientation_after_a_turn_by_hand() {
    let one = [UPRIGHT[0]];
    let mut program = Program::new(&one);
    let turned = [("eDP-1", 0, 0, 1)];

    program.command(
        taking(&one, &turned, 1),
        Command::TurnScreen(
            "eDP-1".to_owned(),
            asus_ux8406_kde_common::rotation::Orientation::LeftUp,
        ),
    );
    assert_eq!(buttons(&program), (true, true));
    program.outputs(showing(&turned), vec![Event::Applied(1)]);
    // Left side up: no further turn counterclockwise.
    program.outputs(showing(&turned), vec![Event::Changed]);
    assert_eq!(buttons(&program), (true, false));
}

#[test]
fn a_turn_that_kwin_refuses_leaves_the_hold_off() {
    let mut program = Program::new(&UPRIGHT);

    program.command(taking(&UPRIGHT, &RIGHT_UP, 1), CLOCKWISE);
    program.outputs(showing(&UPRIGHT), refused(1));
    assert!(program.enabled());
}
