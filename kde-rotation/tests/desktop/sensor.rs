//! The sensor service.

use std::path::PathBuf;
use std::sync::mpsc;

use asus_ux8406_kde_common::rotation::Orientation;
use asus_ux8406_kde_fakes::{Bus, Sensor as Fake};
use asus_ux8406_kde_rotation::desktop::{Desktop, Plasma};
use asus_ux8406_kde_rotation::sensor::{
    Backoff, Change, Report, Sensor, Service, Snapshot, Worker, to_program,
};
use asus_ux8406_kde_rotation::service::Command;

use crate::close;

const fn snapshot(present: bool, orientation: Orientation) -> Snapshot {
    Snapshot {
        present,
        orientation,
    }
}

#[test]
fn the_service_is_seen_as_it_is() {
    let bus = Bus::new();
    let sensor = Sensor::on(bus.connect());
    let look = || Service::snapshot(&sensor);

    assert_eq!(look(), snapshot(false, Orientation::Undefined));

    let mut fake = Fake::new(bus.address(), "left-up");

    assert_eq!(look(), snapshot(true, Orientation::LeftUp));
    fake.turn("right-up");
    assert_eq!(look(), snapshot(true, Orientation::RightUp));
    fake.set_present(false);
    assert_eq!(look(), snapshot(false, Orientation::RightUp));
    fake.start(false, "normal");
    assert_eq!(look(), snapshot(false, Orientation::Normal));
}

#[test]
fn a_claim_and_its_release_reach_the_service() {
    let bus = Bus::new();
    let fake = Fake::new(bus.address(), "normal");
    let sensor = Sensor::on(bus.connect());

    Service::claim(&sensor, true).expect("a claim");
    assert_eq!(fake.claims(), (1, 0));
    Service::claim(&sensor, false).expect("a release");
    assert_eq!(fake.claims(), (1, 1));
    fake.refuse_claims();
    assert!(Service::claim(&sensor, true).is_err());
    assert_eq!(fake.claims(), (1, 1));
}

#[test]
fn each_change_of_the_service_is_told() {
    let bus = Bus::new();
    let connection = bus.connect();
    let (sender, changes) = mpsc::channel();
    let threads = Sensor::on(connection.clone())
        .on_change(move |change| sender.send(change).expect("sent"))
        .expect("the changes");
    // The service comes, and tells two changes.
    let fake = Fake::new(bus.address(), "normal");

    fake.turn("left-up");
    fake.set_present(false);
    close(&connection, &fake.connection());
    for thread in threads {
        thread.join().expect("the end");
    }

    let told: Vec<Change> = changes.iter().collect();
    let count = |wanted| told.iter().filter(|change| **change == wanted).count();

    assert_eq!((count(Change::Property), count(Change::Owner)), (2, 1));
}

#[test]
fn changes_that_cannot_be_followed_are_an_error() {
    let bus = Bus::with_match_rules(1);

    assert!(Worker::spawn(&Sensor::on(bus.connect()), Backoff::DEFAULT, |_| {}).is_err());
}

/// What the program is told, once no one asks any more.
fn told(ask: impl FnOnce(Worker)) -> (Vec<Report>, (u32, u32)) {
    let bus = Bus::new();
    let fake = Fake::new(bus.address(), "left-up");
    let (sender, reports) = mpsc::channel();
    let (worker, thread) =
        Worker::start(Sensor::on(bus.connect()), Backoff::DEFAULT, move |report| {
            sender.send(report).expect("sent");
        });

    ask(worker);
    thread.join().expect("the end");
    (reports.iter().collect(), fake.claims())
}

const fn state(change: Change) -> Report {
    Report::State {
        change,
        snapshot: snapshot(true, Orientation::LeftUp),
    }
}

/// The program asks through the desktop.
#[test]
fn the_worker_does_its_jobs() {
    let bus = Bus::new();

    assert_eq!(
        told(|worker| {
            let desktop = Plasma {
                bus: bus.connect(),
                sensor: Some(worker),
                path: PathBuf::new(),
            };

            desktop.refresh(Change::Owner);
            desktop.claim(true);
            desktop.claim(false);
        }),
        (
            vec![
                state(Change::Owner),
                Report::Claimed(true),
                state(Change::Property),
                Report::Claimed(false),
                state(Change::Property),
            ],
            (1, 1)
        )
    );
}

#[test]
fn the_worker_looks_at_a_change() {
    assert_eq!(
        told(|worker| worker.follower()(Change::Property)),
        (vec![state(Change::Property)], (0, 0))
    );
}

#[test]
fn a_report_becomes_a_command() {
    let (sender, commands) = calloop::channel::channel();

    to_program(sender)(Report::Claimed(true));
    assert_eq!(
        commands.try_recv(),
        Ok(Command::Sensor(Report::Claimed(true)))
    );
}
