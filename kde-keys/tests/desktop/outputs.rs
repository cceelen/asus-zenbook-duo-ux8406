//! The requests that reach KWin, and its answers.

use std::os::unix::net::UnixStream;

use asus_ux8406_kde_common::daemon::Handler;
use asus_ux8406_kde_common::output::{Event, Session};
use asus_ux8406_kde_fakes::{Compositor, Output, Style};
use asus_ux8406_kde_keys::desktop::{Devices, Kwin};
use asus_ux8406_kde_keys::input::Device;
use asus_ux8406_kde_keys::keys::Keys;
use asus_ux8406_kde_keys::service::Command;
use rstest::rstest;
use wayland_client::Connection;

const UPPER: &str = "eDP-1";
const LOWER: &str = "eDP-2";

struct NoDevices;

impl Devices for NoDevices {
    fn list(&self) -> zbus::Result<Vec<Device>> {
        Ok(Vec::new())
    }

    fn set_output(&self, _: &str, _: &str) -> zbus::Result<()> {
        Err(zbus::Error::Unsupported)
    }
}

fn connect(compositor: &Compositor) -> Session {
    let stream = UnixStream::connect(compositor.socket()).expect("socket");

    Session::with(Connection::from_socket(stream).expect("connection")).expect("session")
}

fn start(style: Style) -> (Compositor, Session) {
    let compositor = Compositor::new(
        style,
        vec![
            Output {
                priority: 1,
                ..Output::panel(UPPER, 0, 0)
            },
            Output {
                brightness: 8000,
                ..Output::panel(LOWER, 0, 1440)
            },
        ],
    );
    let session = connect(&compositor);

    (compositor, session)
}

/// KWin 6.8, KWin 6.6, and a KWin older than 6.3 (Debian 13, Leap 16.0): an
/// output version without the priority, a management without a failure reason.
#[rstest]
fn the_key_switches_the_lower_screen_off_and_on(
    #[values(Style::Registry, Style::Globals, Style::Old)] style: Style,
) {
    let (compositor, mut session) = start(style);
    let mut keys = Keys::new(NoDevices, Vec::new());

    // The numbers of the configurations count up from 1.
    for number in 1..=2 {
        keys.command(&mut session, Command::Toggle);
        session.roundtrip().expect("roundtrip");

        let events = session.take_events();

        assert!(events.contains(&Event::Applied(number)), "{events:?}");
        keys.outputs(&mut session, events);
        assert_eq!(compositor.output(LOWER).enabled, number == 2);
        assert_eq!(
            Kwin::state(&session).logical.len(),
            usize::try_from(number).expect("small")
        );
    }
    assert_eq!(
        compositor.requests()[..3],
        [
            format!("{UPPER} position 0 0"),
            format!("{LOWER} enable 0"),
            "apply".to_owned(),
        ]
    );
}

#[test]
fn the_brightness_reaches_kwin() {
    let (compositor, mut session) = start(Style::Registry);
    let mut keys = Keys::new(NoDevices, Vec::new());

    keys.follow_brightness(&mut session);
    session.roundtrip().expect("roundtrip");
    assert_eq!(
        compositor.requests(),
        [format!("{LOWER} brightness 5000"), "apply".to_owned()]
    );

    let mut look = |session: &mut Session| {
        let events = session.take_events();

        keys.outputs(session, events);
        session.roundtrip().expect("roundtrip");
        compositor.requests().len()
    };

    // The answer: the two are equal, and nothing more is sent.
    assert_eq!(look(&mut session), 2);
    assert_eq!(Kwin::panel(&session, LOWER), Kwin::panel(&session, UPPER));

    // Another client changes the lower screen alone: two requests of it, and
    // two of the program.
    let mut other = connect(&compositor);

    other.set_brightness(LOWER, 9000).expect("a configuration");
    other.roundtrip().expect("roundtrip");
    session.roundtrip().expect("roundtrip");
    assert_eq!(look(&mut session), 6);
    assert_eq!(compositor.output(LOWER).brightness, 5000);
}
