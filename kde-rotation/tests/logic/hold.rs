//! A screen turned by hand, and what that does to the rotation.

use asus_ux8406_kde_common::output::Event;
use asus_ux8406_kde_common::rotation::Orientation;
use asus_ux8406_kde_rotation::sensor::Report;
use asus_ux8406_kde_rotation::service::Command;
use rstest::rstest;

use crate::{
    BOTTOM_UP, LEFT_UP, LOWER, LOWER_TURNED, MockKwin, Place, Program, UPPER, UPRIGHT, changed,
    journal, refused, showing, taking, turn_lower,
};

fn upper_left_up() -> Command {
    Command::TurnScreen(UPPER.to_owned(), Orientation::LeftUp)
}

/// With a sensor, and the lower screen turned upside down.
fn turned() -> Program {
    let mut program = Program::claimed(&UPRIGHT);

    program.claims();
    program.command(taking(&UPRIGHT, &LOWER_TURNED, 1), turn_lower());
    program.outputs(
        showing(&LOWER_TURNED),
        vec![Event::Changed, Event::Applied(1)],
    );
    program
}

/// The lower screen was turned upside down, and is away.
fn away() -> Program {
    let mut program = turned();

    program.outputs(showing(&[UPRIGHT[0]]), changed());
    journal::clear();
    program
}

/// The screens as the applet lists them.
fn listed(program: &Program) -> Vec<(String, String, Option<Orientation>)> {
    program
        .status()
        .screens
        .into_iter()
        .map(|screen| (screen.connector, screen.name, screen.orientation))
        .collect()
}

fn entry(
    connector: &str,
    name: &str,
    orientation: Option<Orientation>,
) -> (String, String, Option<Orientation>) {
    (connector.to_owned(), name.to_owned(), orientation)
}

#[test]
fn the_screens_are_listed_with_their_names_and_orientations() {
    assert_eq!(
        listed(&turned()),
        [
            entry(UPPER, "Upper screen", Some(Orientation::Normal)),
            entry(LOWER, "Lower screen", Some(Orientation::BottomUp))
        ]
    );
    assert_eq!(
        listed(&Program::new(&[(UPPER, 0, 0, 4)])),
        [entry(UPPER, "Built-in screen", None)]
    );
}

#[test]
fn a_turn_holds_the_rotation_for_the_session() {
    let mut program = turned();

    assert!(!program.enabled());
    assert_eq!(program.claims(), [false]);
    assert_eq!(
        journal::take(),
        [
            "eDP-2: turned to bottom-up by hand (TurnScreen)",
            "rotation off (TurnScreen)"
        ]
    );
    // The saved setting does not change.
    assert_eq!(program.saved(), []);
    // The sensor does not undo the turn.
    program.sensor(&LOWER_TURNED, Orientation::LeftUp);
    program.settle(showing(&LOWER_TURNED));
}

#[rstest]
#[case::set_enabled(Command::SetEnabled(true), ["SetEnabled: the screens go back under the sensor", "rotation on (SetEnabled)"])]
#[case::toggle(Command::Toggle, ["Toggle: the screens go back under the sensor", "rotation on (Toggle)"])]
fn switching_on_hands_the_screens_back_to_the_sensor(
    #[case] command: Command,
    #[case] lines: [&str; 2],
) {
    let mut program = turned();

    journal::clear();
    program.claims();
    program.command(showing(&LOWER_TURNED), command);
    assert!(program.enabled());
    assert_eq!(program.claims(), [true]);
    assert_eq!(journal::take(), lines);
    program.settle(taking(&LOWER_TURNED, &UPRIGHT, 2));
}

#[test]
fn switching_off_when_held_changes_nothing() {
    let mut program = turned();

    program.command(showing(&LOWER_TURNED), Command::SetEnabled(false));
    assert!(!program.enabled());
    assert_eq!(program.saved(), []);
}

#[test]
fn the_order_of_the_screens_is_kept_until_they_follow_again() {
    // Upside down, the upper screen of the laptop is below the other one.
    let mut program = Program::held(&BOTTOM_UP, Orientation::BottomUp);
    let mixed: [Place; 2] = [(UPPER, 0, 1440, 2), (LOWER, 0, 0, 0)];

    program.command(
        taking(&BOTTOM_UP, &mixed, 1),
        Command::TurnScreen(LOWER.to_owned(), Orientation::Normal),
    );
    program.outputs(showing(&mixed), vec![Event::Changed, Event::Applied(1)]);
    program.command(showing(&mixed), Command::Toggle);
    program.settle(taking(&mixed, &BOTTOM_UP, 2));
}

/// The screens are where the laptop is already: the order is needed no more,
/// and the next turn takes the one that the layout tells.
#[test]
fn the_order_of_the_screens_is_forgotten_where_there_is_nothing_to_turn() {
    let mut program = turned();

    program.command(showing(&LOWER_TURNED), Command::Toggle);
    program.command(
        showing(&LOWER_TURNED),
        Command::Sensor(Report::Claimed(true)),
    );
    program.settle(showing(&UPRIGHT));
    program.outputs(showing(&LOWER_TURNED), changed());
    program.sensor(&LOWER_TURNED, Orientation::LeftUp);
    program.settle(taking(
        &LOWER_TURNED,
        &[(UPPER, 0, 0, 1), (LOWER, 1440, 0, 1)],
        2,
    ));
}

#[test]
fn a_screen_that_comes_back_is_turned_again() {
    let mut program = away();

    program.outputs(taking(&UPRIGHT, &LOWER_TURNED, 2), changed());
    assert_eq!(
        journal::take(),
        ["eDP-2: turned to bottom-up again (the monitors changed)"]
    );
    program.outputs(
        showing(&LOWER_TURNED),
        vec![Event::Changed, Event::Applied(2)],
    );
    assert!(!program.enabled());
}

#[test]
fn a_screen_that_comes_back_after_quit_is_left() {
    let mut program = away();

    program.command(showing(&[UPRIGHT[0]]), Command::Quit);
    program.outputs(showing(&UPRIGHT), changed());
}

#[test]
fn a_mirrored_screen_is_left() {
    let mut program = away();

    program.outputs(showing(&[UPRIGHT[0], (LOWER, 0, 1440, 4)]), changed());
}

#[test]
fn a_screen_that_comes_back_is_turned_one_time_until_kwin_answers() {
    let mut program = away();

    program.outputs(taking(&UPRIGHT, &LOWER_TURNED, 2), changed());
    program.outputs(showing(&UPRIGHT), changed());
}

#[test]
fn two_screens_that_the_compositor_resets_are_turned_one_after_the_other() {
    let both: [Place; 2] = [(UPPER, 0, 0, 1), (LOWER, 0, 2304, 2)];
    let upper: [Place; 2] = [(UPPER, 0, 0, 1), (LOWER, 0, 2304, 0)];
    let mut program = turned();

    program.command(taking(&LOWER_TURNED, &both, 2), upper_left_up());
    program.outputs(showing(&both), vec![Event::Changed, Event::Applied(2)]);
    program.outputs(taking(&UPRIGHT, &upper, 3), changed());
    program.outputs(showing(&upper), vec![Event::Applied(3)]);
    program.outputs(taking(&upper, &both, 4), changed());
}

#[test]
fn a_turn_that_kwin_refuses_is_not_held() {
    let mut program = Program::claimed(&UPRIGHT);

    program.claims();
    program.command(taking(&UPRIGHT, &LOWER_TURNED, 1), turn_lower());
    program.outputs(showing(&UPRIGHT), refused(1));
    assert!(program.enabled());
    assert_eq!(program.claims(), [false, true]);
    assert_eq!(
        journal::take().last().expect("a line"),
        "KWin did not take the turn: no"
    );
}

/// The screens are on hold because of the other one.
#[test]
fn a_turn_again_that_kwin_refuses_drops_the_hold_of_that_screen() {
    let mut program = away();

    program.outputs(taking(&UPRIGHT, &LOWER_TURNED, 2), changed());
    program.outputs(showing(&UPRIGHT), refused(2));
    assert_eq!(
        journal::take().last().expect("a line"),
        "eDP-2 is not held any more: KWin did not take the turn: no"
    );
    assert!(!program.enabled());
    program.outputs(showing(&UPRIGHT), changed());
}

#[test]
fn the_last_screen_that_is_not_held_hands_the_screens_to_the_sensor() {
    let one = [UPRIGHT[0]];
    let turned = [(UPPER, 0, 0, 2)];
    let mut program = Program::claimed(&one);

    program.command(
        taking(&one, &turned, 1),
        Command::TurnScreen(UPPER.to_owned(), Orientation::BottomUp),
    );
    program.outputs(showing(&turned), vec![Event::Changed, Event::Applied(1)]);
    program.outputs(showing(&[]), changed());
    program.outputs(taking(&one, &turned, 2), changed());
    program.claims();
    program.outputs(showing(&one), refused(2));
    assert!(program.enabled());
    assert_eq!(program.claims(), [true]);
    // The screens follow soon.
    assert!(program.tick(showing(&one)).is_some());
}

/// No turn is possible: an unknown screen, a turn that waits for KWin, or the
/// end of the program.
fn cannot(program: &mut Program, kwin: MockKwin, connector: &str, line: &str) {
    journal::clear();
    program.command(
        kwin,
        Command::TurnScreen(connector.to_owned(), Orientation::LeftUp),
    );
    assert_eq!(journal::take(), [line]);
}

#[test]
fn a_screen_that_is_not_there_is_not_turned() {
    let mut program = Program::claimed(&UPRIGHT);

    cannot(
        &mut program,
        showing(&UPRIGHT),
        "DP-9",
        "DP-9: cannot be turned to left-up now (TurnScreen)",
    );
    assert!(program.enabled());
}

const UPPER_CANNOT: &str = "eDP-1: cannot be turned to left-up now (TurnScreen)";

#[test]
fn a_turn_is_refused_while_the_first_waits() {
    let mut program = Program::claimed(&UPRIGHT);

    program.command(taking(&UPRIGHT, &LOWER_TURNED, 1), turn_lower());
    cannot(&mut program, showing(&UPRIGHT), UPPER, UPPER_CANNOT);
}

#[test]
fn a_turn_is_refused_after_quit() {
    let mut program = Program::claimed(&UPRIGHT);

    program.command(showing(&UPRIGHT), Command::Quit);
    cannot(&mut program, showing(&UPRIGHT), UPPER, UPPER_CANNOT);
}

#[test]
fn a_turn_is_refused_while_the_first_waits_and_after_quit() {
    let mut program = Program::claimed(&UPRIGHT);

    program.command(taking(&UPRIGHT, &LOWER_TURNED, 1), turn_lower());
    program.command(showing(&UPRIGHT), Command::Quit);
    cannot(&mut program, showing(&UPRIGHT), UPPER, UPPER_CANNOT);
}

/// A layout that follows the sensor waits for KWin: that is no turn by hand.
#[test]
fn a_turn_is_possible_while_a_layout_waits_for_kwin() {
    let mut program = Program::claimed(&UPRIGHT);

    program.sensor(&UPRIGHT, Orientation::LeftUp);
    program.settle(taking(&UPRIGHT, &LEFT_UP, 1));
    program.command(taking(&UPRIGHT, &LOWER_TURNED, 2), turn_lower());
}
