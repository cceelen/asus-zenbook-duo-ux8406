//! The switch: the applet, the shortcut, and the saved setting.

use asus_ux8406_kde_common::rotation::Orientation;
use asus_ux8406_kde_rotation::config::Config;
use asus_ux8406_kde_rotation::service::Command;
use rstest::rstest;

use crate::{LEFT_UP, Program, UPRIGHT, journal, showing, taking};

const fn off() -> Config {
    Config {
        enabled: false,
        policies: std::collections::BTreeMap::new(),
    }
}

#[rstest]
#[case::toggle(Command::Toggle, Command::Toggle, ["rotation off (Toggle)", "rotation on (Toggle)"])]
#[case::shortcut(Command::Shortcut, Command::Shortcut, ["rotation off (shortcut)", "rotation on (shortcut)"])]
#[case::set(Command::SetEnabled(false), Command::SetEnabled(true), ["rotation off (SetEnabled)", "rotation on (SetEnabled)"])]
fn the_switch_goes_off_and_on_and_the_journal_says_who_asked(
    #[case] first: Command,
    #[case] second: Command,
    #[case] lines: [&str; 2],
) {
    let mut program = Program::claimed(&UPRIGHT);

    program.command(showing(&UPRIGHT), first);
    assert!(!program.enabled());
    assert_eq!(program.saved(), [off()]);
    program.command(showing(&UPRIGHT), second);
    assert!(program.enabled());
    assert_eq!(program.saved(), [Config::default()]);
    assert_eq!(journal::take(), lines);
}

#[rstest]
#[case::on(Config::default())]
#[case::off(off())]
fn a_request_for_the_state_that_holds_changes_nothing(#[case] config: Config) {
    let enabled = config.enabled;
    let mut program = Program::start(showing(&UPRIGHT), config);

    program.command(showing(&UPRIGHT), Command::SetEnabled(enabled));
    assert_eq!(program.enabled(), enabled);
    assert_eq!(program.saved(), []);
    assert_eq!(journal::take(), Vec::<String>::new());
}

#[test]
fn off_in_the_configuration_nothing_is_claimed() {
    let mut program = Program::start(showing(&UPRIGHT), off());

    program.sensor(&UPRIGHT, Orientation::LeftUp);
    program.settle(showing(&UPRIGHT));
    assert_eq!(program.claims(), []);
    assert!(!program.enabled());
}

#[test]
fn switched_off_the_screens_stay_and_switched_on_they_follow() {
    let mut program = Program::claimed(&UPRIGHT);

    program.command(showing(&UPRIGHT), Command::SetEnabled(false));
    program.sensor(&UPRIGHT, Orientation::LeftUp);
    program.settle(showing(&UPRIGHT));
    program.command(showing(&UPRIGHT), Command::SetEnabled(true));
    program.settle(taking(&UPRIGHT, &LEFT_UP, 1));
}
