//! The requests that reach KWin, and its answers.

use std::sync::Arc;

use asus_ux8406_kde_common::daemon::Handler;
use asus_ux8406_kde_common::output::{Event, Session};
use asus_ux8406_kde_common::rotation::{Direction, Orientation};
use asus_ux8406_kde_fakes::{Bus, Compositor, Output, Style};
use asus_ux8406_kde_rotation::config::{Config, load};
use asus_ux8406_kde_rotation::desktop::Plasma;
use asus_ux8406_kde_rotation::rotation::Rotation;
use asus_ux8406_kde_rotation::service::Command;
use rstest::rstest;
use tempfile::TempDir;

const UPPER: &str = "eDP-1";
const LOWER: &str = "eDP-2";

struct Program {
    compositor: Compositor,
    session: Session,
    rotation: Rotation<Plasma>,
    dir: TempDir,
    _bus: Bus,
}

impl Program {
    fn new(style: Style) -> Self {
        let compositor = Compositor::new(
            style,
            vec![Output::panel(UPPER, 0, 0), Output::panel(LOWER, 0, 1440)],
        );
        let bus = Bus::new();
        let dir = TempDir::new().expect("directory");
        let mut session = Session::with(compositor.connect()).expect("session");
        let desktop = Plasma {
            bus: bus.connect(),
            sensor: None,
            path: dir.path().join("config.toml"),
        };
        let rotation = Rotation::new(&mut session, desktop, Config::default(), Arc::default());

        Self {
            compositor,
            session,
            rotation,
            dir,
            _bus: bus,
        }
    }

    /// Give the program what KWin has said, and KWin what it asks.
    fn turn(&mut self) -> Vec<Event> {
        self.session.roundtrip().expect("roundtrip");

        let events = self.session.take_events();

        self.rotation.outputs(&mut self.session, events.clone());
        self.session.roundtrip().expect("roundtrip");
        events
    }

    fn command(&mut self, command: Command) {
        self.rotation.command(&mut self.session, command);
    }

    fn place(&self, name: &str) -> (i32, i32, u32) {
        let output = self.compositor.output(name);

        (output.x, output.y, output.transform)
    }
}

#[test]
fn the_policies_reach_kwin_and_the_file() {
    let mut program = Program::new(Style::Registry);

    assert!(program.turn().contains(&Event::Applied(1)));
    assert_eq!(program.compositor.output(UPPER).policy, 0);
    assert_eq!(program.compositor.output(LOWER).policy, 0);
    assert_eq!(
        load(&program.dir.path().join("config.toml")).expect("configuration"),
        Config {
            enabled: true,
            policies: [UPPER, LOWER]
                .map(|name| (name.to_owned(), "in-tablet-mode".to_owned()))
                .into(),
        }
    );
}

#[rstest]
fn the_layouts_reach_kwin(#[values(Style::Registry, Style::Old)] style: Style) {
    let mut program = Program::new(style);

    program.turn();
    program.command(Command::Turn(Direction::Clockwise));
    program.turn();
    assert_eq!(program.place(UPPER), (0, 0, 3));
    assert_eq!(program.place(LOWER), (1440, 0, 3));
    program.command(Command::TurnScreen(LOWER.to_owned(), Orientation::Normal));
    program.turn();
    assert_eq!(program.place(LOWER).2, 0);
    // KWin's answer reached the program: the next turn is possible.
    program.command(Command::TurnScreen(UPPER.to_owned(), Orientation::Normal));
    program.turn();
    assert_eq!(program.place(UPPER).2, 0);
}

#[test]
fn the_clock_tells_when_to_come_again() {
    let mut program = Program::new(Style::Registry);

    program.turn();
    assert!(program.rotation.tick(&mut program.session).is_some());
}

#[test]
fn it_is_done_after_quit() {
    let mut program = Program::new(Style::Registry);

    assert!(!program.rotation.done());
    program.command(Command::Quit);
    assert!(program.rotation.done());
}
