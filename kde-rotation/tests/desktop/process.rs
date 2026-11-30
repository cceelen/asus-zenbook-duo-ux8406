//! The program of the session, as `restore` sees it.

use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use asus_ux8406_kde_fakes::{Bus, journal};
use asus_ux8406_kde_rotation::restore::{Running, wait_ended};
use asus_ux8406_kde_rotation::service;
use zbus::blocking::connection::Builder;
use zbus::blocking::{Connection, MessageIterator};
use zbus::message::Flags;
use zbus::object_server::Interface;

/// No test waits that long: what it waits for comes.
const LONG: Duration = Duration::MAX;

/// A program that lets the name go when it is asked to quit.
struct Ends;

#[zbus::interface(name = "io.github.cceelen.BuiltinScreenRotation")]
impl Ends {
    async fn quit(&self, #[zbus(connection)] connection: &zbus::Connection) {
        connection
            .call_method(
                Some("org.freedesktop.DBus"),
                "/org/freedesktop/DBus",
                Some("org.freedesktop.DBus"),
                "ReleaseName",
                &(service::NAME,),
            )
            .await
            .map(drop)
            .expect("the release");
    }
}

/// A program that answers, and stays.
struct Stays(AtomicU32);

#[zbus::interface(name = "io.github.cceelen.BuiltinScreenRotation")]
impl Stays {
    fn quit(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// A connection that owns the name, and serves this program: it takes calls
/// from then on.
fn owner(bus: &Bus, program: impl Interface) -> Connection {
    let owner = Builder::address(bus.address())
        .and_then(|builder| builder.serve_at(service::PATH, program))
        .and_then(Builder::build)
        .expect("a connection");

    // The plain call: the helper of the library follows the answer with a
    // match rule.
    owner
        .call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "RequestName",
            &(service::NAME, 0_u32),
        )
        .expect("the name");
    owner
}

/// A connection that owns the name, and stays.
fn stays(bus: &Bus) -> Connection {
    owner(bus, Stays(AtomicU32::new(0)))
}

#[test]
fn the_process_is_that_of_the_owner_of_the_name() {
    let bus = Bus::new();
    let restore = bus.connect();

    assert_eq!(restore.process(), None);

    let _owner = stays(&bus);

    assert_eq!(restore.process(), Some(std::process::id()));
}

#[test]
fn a_program_that_quits_lets_the_name_go() {
    let bus = Bus::new();
    let _owner = owner(&bus, Ends);

    assert!(bus.connect().quit(LONG));
}

/// The program is not asked for an answer: one that hangs gives none.
#[test]
fn a_program_that_does_not_quit_keeps_the_name() {
    let bus = Bus::new();
    let owner = stays(&bus);
    let mut calls = MessageIterator::from(&owner);

    assert!(!bus.connect().quit(Duration::ZERO));

    let flags = calls
        .find_map(|call| {
            let call = call.expect("a call");
            let header = call.header();

            (header.member()?.as_str() == "Quit").then(|| header.primary().flags())
        })
        .expect("the call");

    assert!(flags.contains(Flags::NoReplyExpected));
}

/// The end is not followed: there is nothing to wait for.
#[test]
fn a_bus_that_takes_no_match_rule_is_said() {
    let bus = Bus::with_match_rules(0);
    let _owner = stays(&bus);

    journal::start();
    assert!(bus.connect().quit(LONG));
    assert!(journal::take()[0].starts_with("the end of the program is not followed on the bus: "));
}

#[test]
fn a_process_that_runs_on_has_not_ended() {
    let bus = Bus::new();
    let restore = bus.connect();

    assert!(!restore.ended(std::process::id(), Duration::ZERO));
}

#[test]
fn the_end_of_a_process_is_waited_for() {
    // It ends with its input.
    let mut child = Command::new("cat")
        .stdin(Stdio::piped())
        .spawn()
        .expect("cat");

    assert!(!wait_ended(child.id(), Duration::ZERO));
    drop(child.stdin.take());
    assert!(wait_ended(child.id(), LONG));
    child.wait().expect("the end");
}

#[test]
fn a_process_that_is_gone_has_ended() {
    let mut child = Command::new("true").spawn().expect("true");
    let id = child.id();
    let bus = Bus::new();

    child.wait().expect("the end");
    assert!(bus.connect().ended(id, LONG));
}

#[test]
fn a_number_that_is_no_process_has_ended() {
    assert!(wait_ended(u32::MAX, LONG));
    assert!(wait_ended(0, LONG));
}
