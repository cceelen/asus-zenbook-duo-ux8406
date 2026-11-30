//! The requests that reach KWin, and its answers.

use asus_ux8406_kde_common::daemon::Handler;
use asus_ux8406_kde_common::output::{Event, Session};
use asus_ux8406_kde_fakes::{Compositor, Output, Style};
use asus_ux8406_kde_keys::desktop::{Devices, Kwin};
use asus_ux8406_kde_keys::input::Device;
use asus_ux8406_kde_keys::keys::Keys;
use asus_ux8406_kde_keys::service::Command;
use rstest::rstest;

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
    Session::with(compositor.connect()).expect("session")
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

/// Give the program what KWin has said, and KWin what it asks.
fn turn(keys: &mut Keys<NoDevices>, session: &mut Session) -> Vec<Event> {
    session.roundtrip().expect("roundtrip");

    let events = session.take_events();

    keys.outputs(session, events.clone());
    session.roundtrip().expect("roundtrip");
    events
}

/// KWin 6.8, KWin 6.6, and a KWin older than 6.3 (Debian 13, Leap 16.0): an
/// output version without the priority, a management without a failure reason.
#[rstest]
fn the_key_switches_the_lower_screen_off_and_on(
    #[values(Style::Registry, Style::Globals, Style::Old)] style: Style,
) {
    let (compositor, mut session) = start(style);
    let mut keys = Keys::new(NoDevices, Vec::new());

    keys.command(&mut session, Command::Toggle);
    assert!(turn(&mut keys, &mut session).contains(&Event::Applied(1)));
    assert!(!compositor.output(LOWER).enabled);
    assert_eq!(
        compositor.requests()[..3],
        [
            "eDP-1 position 0 0".to_owned(),
            "eDP-2 enable 0".to_owned(),
            "apply".to_owned(),
        ]
    );

    keys.command(&mut session, Command::Toggle);
    turn(&mut keys, &mut session);
    assert!(compositor.output(LOWER).enabled);
}

#[test]
fn the_brightness_reaches_kwin_one_time() {
    let (compositor, mut session) = start(Style::Registry);
    let mut keys = Keys::new(NoDevices, Vec::new());

    keys.follow_brightness(&mut session);
    turn(&mut keys, &mut session);
    assert_eq!(
        compositor.requests(),
        ["eDP-2 brightness 5000".to_owned(), "apply".to_owned()]
    );
    assert_eq!(Kwin::panel(&session, LOWER), Kwin::panel(&session, UPPER));
}

#[test]
fn a_change_by_another_client_is_set_back() {
    let (compositor, mut session) = start(Style::Registry);
    let mut keys = Keys::new(NoDevices, Vec::new());
    let mut other = connect(&compositor);

    keys.follow_brightness(&mut session);
    turn(&mut keys, &mut session);
    other.set_brightness(LOWER, 9000).expect("a configuration");
    other.roundtrip().expect("roundtrip");
    turn(&mut keys, &mut session);
    assert_eq!(
        compositor.requests()[2..],
        [
            "eDP-2 brightness 9000".to_owned(),
            "apply".to_owned(),
            "eDP-2 brightness 5000".to_owned(),
            "apply".to_owned(),
        ]
    );
}
