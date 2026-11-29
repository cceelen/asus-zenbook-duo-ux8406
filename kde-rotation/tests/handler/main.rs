//! The program after `Quit`, called directly: each request to the fake KWin
//! is answered before the next step.

use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use asus_ux8406_kde_common::daemon::Handler;
use asus_ux8406_kde_common::output::{Event, Session};
use asus_ux8406_kde_common::rotation::Orientation;
use asus_ux8406_kde_fakes::{Bus, Compositor, Output, Style};
use asus_ux8406_kde_rotation::config::Config;
use asus_ux8406_kde_rotation::rotation::Rotation;
use asus_ux8406_kde_rotation::service::Command;
use rstest::rstest;
use tempfile::TempDir;
use wayland_client::Connection;

const LOWER: &str = "eDP-2";

fn connect(compositor: &Compositor) -> Session {
    let stream = UnixStream::connect(compositor.socket()).expect("socket");

    Session::with(Connection::from_socket(stream).expect("connection")).expect("session")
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

/// The session has not read the new policy of the first request: without
/// `Quit`, a change gives the request again.
#[rstest]
#[case::running(false, 2)]
#[case::after_quit(true, 1)]
fn the_policy_after_quit_is_left(#[case] quit: bool, #[case] requests: usize) {
    let mut program = Program::new();

    if quit {
        program.command(Command::Quit);
    }
    program
        .rotation
        .outputs(&mut program.session, vec![Event::Changed]);
    program.session.roundtrip().expect("roundtrip");

    let sent = program.compositor.requests();

    assert_eq!(program.rotation.done(), quit);
    assert_eq!(
        sent.iter().filter(|request| *request == "apply").count(),
        requests,
        "{sent:?}"
    );
}

#[rstest]
#[case::running(false, 2)]
#[case::after_quit(true, 0)]
fn a_screen_that_comes_back_after_quit_is_left(#[case] quit: bool, #[case] transform: u32) {
    let mut program = Program::new();
    let mut other = connect(&program.compositor);

    program.turn();
    program.command(Command::TurnScreen(LOWER.to_owned(), Orientation::BottomUp));
    program.turn();
    assert_eq!(program.compositor.output(LOWER).transform, 2);

    let mut layout = other.outputs.state().logical;
    let number = other.apply(&layout[..1]);

    assert_eq!(other.wait(number).expect("answer"), Ok(()));
    program.turn();
    if quit {
        program.command(Command::Quit);
    }
    layout[1].transform = 0;

    let number = other.apply(&layout);

    assert_eq!(other.wait(number).expect("answer"), Ok(()));
    program.turn();
    assert_eq!(program.compositor.output(LOWER).transform, transform);
}
