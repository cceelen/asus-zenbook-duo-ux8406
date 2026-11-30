//! What the applet can read and ask on the session bus.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use asus_ux8406_kde_common::rotation::{Control, Direction, Orientation, Screen};
use asus_ux8406_kde_fakes::Bus;
use asus_ux8406_kde_rotation::desktop::{Desktop, Plasma};
use asus_ux8406_kde_rotation::service::{Command, NAME, PATH, Status, serve};
use calloop::channel::{Channel, channel};
use rstest::rstest;
use zbus::blocking::Connection;
use zbus::blocking::connection::Builder;
use zbus::zvariant::OwnedValue;

struct Served {
    _bus: Bus,
    program: Connection,
    applet: Connection,
    commands: Channel<Command>,
    stopping: Arc<AtomicBool>,
}

fn status(enabled: bool, clockwise: bool) -> Status {
    Status {
        enabled,
        screens: vec![
            Screen {
                connector: "eDP-1".to_owned(),
                name: "Upper screen".to_owned(),
                orientation: Some(Orientation::LeftUp),
            },
            Screen {
                connector: "eDP-2".to_owned(),
                name: "Lower screen".to_owned(),
                orientation: None,
            },
        ],
        control: Control::Switch,
        clockwise,
        counterclockwise: !clockwise,
    }
}

fn served() -> Served {
    let bus = Bus::new();
    let (sender, commands) = channel();
    let stopping = Arc::new(AtomicBool::new(false));
    let program = serve(
        Builder::address(bus.address()),
        sender,
        status(true, false),
        Arc::clone(&stopping),
    )
    .expect("the service");
    let applet = bus.connect();

    Served {
        _bus: bus,
        program,
        applet,
        commands,
        stopping,
    }
}

impl Served {
    fn call<B>(&self, method: &str, body: &B) -> zbus::Result<()>
    where
        B: serde::Serialize + zbus::zvariant::DynamicType,
    {
        self.applet
            .call_method(Some(NAME), PATH, Some(NAME), method, body)
            .map(drop)
    }

    fn property(&self, name: &str) -> OwnedValue {
        self.applet
            .call_method(
                Some(NAME),
                PATH,
                Some("org.freedesktop.DBus.Properties"),
                "Get",
                &(NAME, name),
            )
            .and_then(|reply| reply.body().deserialize::<OwnedValue>())
            .expect("property")
    }

    fn flags(&self) -> [bool; 3] {
        ["Enabled", "CanTurnClockwise", "CanTurnCounterclockwise"]
            .map(|name| bool::try_from(self.property(name)).expect("flag"))
    }
}

#[test]
fn the_properties_are_those_of_the_status() {
    let served = served();

    assert_eq!(served.flags(), [true, false, true]);
    assert_eq!(
        String::try_from(served.property("Control")).expect("text"),
        "switch"
    );
    assert_eq!(
        Vec::<(String, String, String)>::try_from(served.property("Screens")).expect("a list"),
        [
            ("eDP-1", "Upper screen", "left-up"),
            ("eDP-2", "Lower screen", "")
        ]
        .map(|(connector, name, turned)| (
            connector.to_owned(),
            name.to_owned(),
            turned.to_owned()
        ))
    );
}

#[test]
fn a_new_status_is_shown_and_each_property_is_told() {
    let served = served();
    let proxy = zbus::blocking::MessageIterator::for_match_rule(
        zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .member("PropertiesChanged")
            .expect("a rule")
            .build(),
        &served.applet,
        None,
    )
    .expect("the signals");

    Plasma {
        bus: served.program.clone(),
        sensor: None,
        path: PathBuf::new(),
    }
    .publish(status(false, true));
    assert_eq!(served.flags(), [false, true, false]);

    let told: Vec<String> = proxy
        .take(5)
        .map(|message| {
            let message = message.expect("a signal");
            let body = message.body();
            let (_, changed, _): (
                String,
                std::collections::HashMap<String, OwnedValue>,
                Vec<String>,
            ) = body.deserialize().expect("properties");

            changed.into_keys().collect()
        })
        .collect();

    assert_eq!(
        told,
        [
            "Enabled",
            "Control",
            "Screens",
            "CanTurnClockwise",
            "CanTurnCounterclockwise"
        ]
    );
}

#[test]
fn the_calls_become_commands() {
    let served = served();

    served.call("SetEnabled", &(false,)).expect("call");
    served.call("Toggle", &()).expect("call");
    served
        .call("TurnScreen", &("eDP-2", "bottom-up"))
        .expect("call");
    served.call("Turn", &("clockwise",)).expect("call");
    assert!(!served.stopping.load(Ordering::SeqCst));
    served.call("Quit", &()).expect("call");
    assert!(served.stopping.load(Ordering::SeqCst));
    assert_eq!(
        std::iter::from_fn(|| served.commands.try_recv().ok()).collect::<Vec<_>>(),
        [
            Command::SetEnabled(false),
            Command::Toggle,
            Command::TurnScreen("eDP-2".to_owned(), Orientation::BottomUp),
            Command::Turn(Direction::Clockwise),
            Command::Quit,
        ]
    );
}

#[rstest]
#[case::turn("Turn", &["sideways"], "no direction: sideways")]
#[case::screen("TurnScreen", &["eDP-2", "sideways"], "no orientation: sideways")]
fn a_text_that_is_none_is_refused(
    #[case] method: &str,
    #[case] body: &[&str],
    #[case] reason: &str,
) {
    let served = served();
    let error = match body {
        [direction] => served.call(method, &(direction,)),
        [connector, orientation] => served.call(method, &(connector, orientation)),
        _ => Ok(()),
    }
    .expect_err("refused");

    assert!(error.to_string().contains(reason), "{error}");
    assert!(served.commands.try_recv().is_err());
}
