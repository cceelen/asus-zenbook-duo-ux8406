//! The program after `Quit`, called directly: each request to the fake KWin
//! is answered before the next step.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use asus_ux8406_kde_common::daemon::Handler;
use asus_ux8406_kde_common::geometry::Monitor;
use asus_ux8406_kde_common::output::{Event, Session};
use asus_ux8406_kde_common::rotation::Orientation;
use asus_ux8406_kde_fakes::{Bus, Compositor, Output, Style};
use asus_ux8406_kde_rotation::config::Config;
use asus_ux8406_kde_rotation::rotation::Rotation;
use asus_ux8406_kde_rotation::service::Command;
use tempfile::TempDir;

const LOWER: &str = "eDP-2";

fn connect(compositor: &Compositor) -> Session {
    Session::with(compositor.connect()).expect("session")
}

fn screen(connector: &str, y: i32) -> Monitor {
    Monitor {
        x: 0,
        y,
        scale: 1.25,
        transform: 0,
        primary: false,
        connectors: vec![connector.to_owned()],
    }
}

/// Another program gives KWin a layout.
fn apply(other: &mut Session, layout: &[Monitor]) {
    let number = other.apply(layout);

    other.roundtrip().expect("roundtrip");
    assert!(other.take_events().contains(&Event::Applied(number)));
}

struct Program {
    compositor: Compositor,
    session: Session,
    rotation: Rotation,
    _bus: Bus,
    _dir: TempDir,
}

impl Program {
    fn new() -> Self {
        let compositor = Compositor::new(
            Style::Registry,
            vec![Output::panel("eDP-1", 0, 0), Output::panel(LOWER, 0, 1440)],
        );
        let bus = Bus::new();
        let dir = TempDir::new().expect("directory");
        let mut session = connect(&compositor);
        let rotation = Rotation::new(
            &mut session,
            bus.connect(),
            None,
            dir.path().join("config.toml"),
            Config::default(),
            Arc::new(AtomicBool::new(false)),
        );

        Self {
            compositor,
            session,
            rotation,
            _bus: bus,
            _dir: dir,
        }
    }

    /// Give the program what KWin has said, and KWin what it asks.
    fn turn(&mut self) {
        self.session.roundtrip().expect("roundtrip");

        let events = self.session.take_events();

        self.rotation.outputs(&mut self.session, events);
        self.session.roundtrip().expect("roundtrip");
    }

    fn command(&mut self, command: Command) {
        self.rotation.command(&mut self.session, command);
    }
}

/// How many requests KWin got after one more change. The session has not read
/// the answer to the first one: it still has the policy from before.
fn policy_requests(program: &mut Program) -> usize {
    program
        .rotation
        .outputs(&mut program.session, vec![Event::Changed]);
    program.session.roundtrip().expect("roundtrip");
    program
        .compositor
        .requests()
        .iter()
        .filter(|request| *request == "apply")
        .count()
}

#[test]
fn a_change_sets_the_policy_again() {
    assert_eq!(policy_requests(&mut Program::new()), 2);
}

#[test]
fn a_change_after_quit_sets_no_policy() {
    let mut program = Program::new();

    program.command(Command::Quit);
    assert!(program.rotation.done());
    assert_eq!(policy_requests(&mut program), 1);
}

/// The lower screen was turned by hand and is away.
fn turned_and_away() -> (Program, Session) {
    let mut program = Program::new();
    let mut other = connect(&program.compositor);

    program.turn();
    program.command(Command::TurnScreen(LOWER.to_owned(), Orientation::BottomUp));
    program.turn();
    assert_eq!(program.compositor.output(LOWER).transform, 2);
    apply(&mut other, &[screen("eDP-1", 0)]);
    program.turn();
    (program, other)
}

/// The transform of the lower screen after it came back upright.
fn comes_back(mut program: Program, mut other: Session) -> u32 {
    apply(&mut other, &[screen("eDP-1", 0), screen(LOWER, 1440)]);
    program.turn();
    program.compositor.output(LOWER).transform
}

#[test]
fn a_screen_that_comes_back_is_turned_again() {
    let (program, other) = turned_and_away();

    assert_eq!(comes_back(program, other), 2);
}

#[test]
fn a_screen_that_comes_back_after_quit_is_left() {
    let (mut program, other) = turned_and_away();

    program.command(Command::Quit);
    assert_eq!(comes_back(program, other), 0);
}
