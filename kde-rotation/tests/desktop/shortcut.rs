//! The global shortcut "Toggle auto-rotate", registered with kglobalacceld.

use std::sync::mpsc;

use asus_ux8406_kde_fakes::{Accel, Bus, journal};
use asus_ux8406_kde_rotation::service::Command;
use asus_ux8406_kde_rotation::shortcut::{ACTION, COMPONENT, follow, try_register, watch};

use crate::close;

/// A registration is a call and two of keys, with no key and no default key.
#[test]
fn the_action_is_registered_with_no_key_and_no_default_key() {
    let bus = Bus::new();
    let accel = Accel::new(bus.address());

    journal::start();
    try_register(&bus.connect());
    assert_eq!(
        accel.registered(),
        [[
            COMPONENT,
            ACTION,
            "Auto-rotate screens",
            "Toggle auto-rotate"
        ]
        .map(str::to_owned)
        .to_vec()]
    );
    assert_eq!(
        accel
            .keys()
            .iter()
            .map(|(_, flags, keys)| (*flags, *keys))
            .collect::<Vec<_>>(),
        [(2, 0), (8, 0)]
    );
    assert_eq!(journal::take(), Vec::<String>::new());
}

#[test]
fn without_kglobalacceld_the_journal_says_so() {
    journal::start();
    let bus = Bus::new();

    try_register(&bus.connect());
    assert!(journal::take()[0].starts_with("global shortcut: not registered: "));
}

#[test]
fn it_registers_at_the_start_and_when_kglobalacceld_comes_and_tells_its_key() {
    let bus = Bus::new();
    let connection = bus.connect();
    let (register, registrations) = mpsc::channel();
    let (pressed, keys) = mpsc::channel();
    let threads = watch(
        &connection,
        move || register.send(()).expect("sent"),
        move || pressed.send(()).expect("sent"),
    )
    .expect("threads");
    let mut accel = Accel::absent(bus.address());

    accel.start();
    accel.stop();
    accel.start();
    accel.press(COMPONENT, "Other");
    accel.press("another-component", ACTION);
    accel.press(COMPONENT, ACTION);
    close(&connection, &accel.connection());
    for thread in threads {
        thread.join().expect("the end");
    }
    assert_eq!(registrations.iter().count(), 3);
    assert_eq!(keys.iter().count(), 1);
}

#[test]
fn the_key_becomes_a_command() {
    let bus = Bus::new();
    let connection = bus.connect();
    let (sender, commands) = calloop::channel::channel();
    let threads = follow(&connection, sender).expect("threads");
    let accel = Accel::new(bus.address());

    accel.press(COMPONENT, ACTION);
    close(&connection, &accel.connection());
    for thread in threads {
        thread.join().expect("the end");
    }
    assert_eq!(commands.try_recv(), Ok(Command::Shortcut));
    assert!(commands.try_recv().is_err());
}
