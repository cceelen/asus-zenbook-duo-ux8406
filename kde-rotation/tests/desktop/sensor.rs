//! The sensor service.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread::JoinHandle;

use asus_ux8406_kde_common::rotation::Orientation;
use asus_ux8406_kde_fakes::{Bus, Sensor as Fake};
use asus_ux8406_kde_rotation::desktop::{Desktop, Plasma};
use asus_ux8406_kde_rotation::sensor::{
    Backoff, Change, Job, Report, Sensor, Service, Snapshot, Worker, to_program,
};
use asus_ux8406_kde_rotation::service::Command;
use zbus::blocking::Connection;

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

    let mut told: Vec<Change> = changes.iter().collect();

    // Each of the two threads tells its changes: their order is not given.
    told.sort_by_key(|change| *change == Change::Owner);
    assert_eq!(told, [Change::Property, Change::Property, Change::Owner]);
}

#[test]
fn changes_that_cannot_be_followed_are_an_error_and_start_no_worker() {
    let bus = Bus::with_match_rules(1);
    let (sender, reports) = mpsc::channel();
    let worker = Worker::spawn(Sensor::on(bus.connect()), Backoff::DEFAULT, move |report| {
        sender.send(report).expect("sent");
    });

    assert!(worker.is_err());
    // No one can report any more.
    assert_eq!(reports.try_recv(), Err(mpsc::TryRecvError::Disconnected));
}

/// A worker, the fake service, and the reports.
struct Started {
    _bus: Bus,
    connection: Connection,
    fake: Fake,
    worker: Worker,
    threads: Vec<JoinHandle<()>>,
    reports: Receiver<Report>,
}

fn started() -> Started {
    let bus = Bus::new();
    let connection = bus.connect();
    let fake = Fake::new(bus.address(), "left-up");
    let (sender, reports) = mpsc::channel();
    let (worker, threads) = Worker::spawn(
        Sensor::on(connection.clone()),
        Backoff::DEFAULT,
        move |report| {
            sender.send(report).expect("sent");
        },
    )
    .expect("worker");

    Started {
        _bus: bus,
        connection,
        fake,
        worker,
        threads,
        reports,
    }
}

/// What made the worker report, in the order of the reports.
fn changes(reports: &Receiver<Report>) -> Vec<Change> {
    reports
        .iter()
        .filter_map(|report| match report {
            Report::State { change, .. } => Some(change),
            Report::Claimed(_) => None,
        })
        .collect()
}

#[test]
fn a_turn_of_the_laptop_makes_the_worker_report() {
    let started = started();

    started.fake.turn("right-up");
    close(&started.connection, &started.fake.connection());
    drop(started.worker);
    for thread in started.threads {
        thread.join().expect("the end");
    }
    assert_eq!(changes(&started.reports), [Change::Property]);
}

#[test]
fn the_program_asks_through_the_desktop() {
    let bus = Bus::new();
    let (sender, jobs) = mpsc::channel();
    let desktop = Plasma {
        bus: bus.connect(),
        sensor: Some(Worker::from(sender)),
        path: PathBuf::new(),
    };

    desktop.refresh(Change::Owner);
    desktop.claim(true);
    desktop.claim(false);
    assert_eq!(
        jobs.try_iter().collect::<Vec<_>>(),
        [
            Job::Refresh(Change::Owner),
            Job::Claim(true),
            Job::Claim(false)
        ]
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
