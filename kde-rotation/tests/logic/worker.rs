//! The worker for the sensor service: what it reports, and how it claims.

use std::cell::RefCell;
use std::sync::mpsc;
use std::time::Duration;

use asus_ux8406_kde_common::rotation::Orientation;
use asus_ux8406_kde_fakes::journal;
use asus_ux8406_kde_rotation::sensor::{
    Backoff, Change, Job, Jobs, Next, Report, Service, Snapshot, work,
};
use mockall::Sequence;
use mockall::predicate::eq;

mockall::mock! {
    Jobs {}

    impl Jobs for Jobs {
        fn next(&self, pause: Option<Duration>) -> Next;
    }
}

mockall::mock! {
    Service {}

    impl Service for Service {
        fn snapshot(&self) -> Snapshot;
        fn claim(&self, claim: bool) -> zbus::Result<()>;
    }
}

const SNAPSHOT: Snapshot = Snapshot {
    present: true,
    orientation: Orientation::LeftUp,
};
const LOOK: Report = Report::State {
    change: Change::Property,
    snapshot: SNAPSHOT,
};
const CLAIM: Next = Next::Job(Job::Claim(true));
const RELEASE: Next = Next::Job(Job::Claim(false));

/// An error of the bus.
fn error(name: &'static str) -> zbus::Error {
    let message = zbus::message::Message::method_call("/", "Claim")
        .and_then(|builder| builder.build(&()))
        .expect("a message");

    zbus::Error::MethodError(
        zbus::names::OwnedErrorName::try_from(name).expect("a name"),
        None,
        message,
    )
}

const NO_REPLY: &str = "org.freedesktop.DBus.Error.NoReply";

/// What the worker reports for these waits, each as its pause in seconds and
/// what ends it, and these claims, each as its answer. The last wait is
/// without a pause and has no end but that of the program.
fn reports(waits: &[(Option<u64>, Next)], claims: Vec<(bool, zbus::Result<()>)>) -> Vec<Report> {
    let mut jobs = MockJobs::new();
    let mut service = MockService::new();
    let (mut order, mut calls) = (Sequence::new(), Sequence::new());
    let seen = RefCell::new(Vec::new());

    journal::start();
    for (pause, next) in waits {
        jobs.expect_next()
            .with(eq(pause.map(Duration::from_secs)))
            .once()
            .in_sequence(&mut order)
            .return_const(*next);
    }
    jobs.expect_next()
        .with(eq(None))
        .once()
        .in_sequence(&mut order)
        .return_const(Next::End);
    for (claim, answer) in claims {
        service
            .expect_claim()
            .with(eq(claim))
            .once()
            .in_sequence(&mut calls)
            .return_once(|_| answer);
    }
    service.expect_snapshot().return_const(SNAPSHOT);
    work(&service, Backoff::DEFAULT, &jobs, |report| {
        seen.borrow_mut().push(report);
    });
    seen.into_inner()
}

#[test]
fn a_look_reports_the_service_as_it_is() {
    let look = Next::Job(Job::Refresh(Change::Owner));

    assert_eq!(
        reports(&[(None, look)], vec![]),
        [Report::State {
            change: Change::Owner,
            snapshot: SNAPSHOT
        }]
    );
}

#[test]
fn a_claim_is_reported_and_followed_by_a_look() {
    assert_eq!(
        reports(
            &[(None, CLAIM), (None, RELEASE)],
            vec![(true, Ok(())), (false, Ok(()))]
        ),
        [Report::Claimed(true), LOOK, Report::Claimed(false), LOOK]
    );
}

#[test]
fn a_claim_without_an_answer_is_tried_again_with_longer_pauses() {
    let pauses = [2, 4, 8, 16, 32, 60, 60];
    let mut waits = vec![(None, CLAIM)];

    waits.extend(pauses.map(|pause| (Some(pause), Next::Due)));

    let mut claims: Vec<_> = pauses
        .iter()
        .map(|_| (true, Err(error(NO_REPLY))))
        .collect();

    claims.push((true, Ok(())));
    assert_eq!(reports(&waits, claims), [Report::Claimed(true), LOOK]);
    assert_eq!(
        journal::take()[0],
        "iio-sensor-proxy: no answer, the claim is tried again in 2s"
    );
}

#[rstest::rstest]
#[case("org.freedesktop.DBus.Error.Timeout")]
#[case("org.freedesktop.DBus.Error.TimedOut")]
fn each_error_that_says_no_answer_is_a_reason_to_try_again(#[case] name: &'static str) {
    assert_eq!(
        reports(
            &[(None, CLAIM), (Some(2), Next::Due)],
            vec![(true, Err(error(name))), (true, Ok(()))]
        ),
        [Report::Claimed(true), LOOK]
    );
}

#[rstest::rstest]
#[case::by_the_service(error("org.freedesktop.DBus.Error.AccessDenied"))]
#[case::by_the_connection(zbus::Error::Unsupported)]
fn a_refused_claim_is_not_tried_again(#[case] refusal: zbus::Error) {
    assert_eq!(
        reports(&[(None, CLAIM)], vec![(true, Err(refusal))]),
        [Report::Claimed(false)]
    );
    assert!(journal::take()[0].starts_with("iio-sensor-proxy: "));
}

#[test]
fn a_new_job_replaces_a_claim_that_waits_to_be_tried_again() {
    assert_eq!(
        reports(
            &[(None, CLAIM), (Some(2), RELEASE)],
            vec![(true, Err(error(NO_REPLY))), (false, Ok(()))]
        ),
        [Report::Claimed(false), LOOK]
    );
}

#[test]
fn the_pauses_of_a_new_claim_start_again() {
    reports(
        &[(None, CLAIM), (Some(2), CLAIM), (Some(2), Next::Due)],
        vec![
            (true, Err(error(NO_REPLY))),
            (true, Err(error(NO_REPLY))),
            (true, Ok(())),
        ],
    );
}

#[test]
fn a_look_does_not_end_a_claim_that_waits() {
    assert_eq!(
        reports(
            &[
                (None, CLAIM),
                (Some(2), Next::Job(Job::Refresh(Change::Property))),
                (Some(2), Next::Due),
            ],
            vec![(true, Err(error(NO_REPLY))), (true, Ok(()))]
        ),
        [LOOK, Report::Claimed(true), LOOK]
    );
}

#[test]
fn a_channel_gives_its_jobs_then_the_end() {
    let (sender, jobs) = mpsc::channel();

    sender.send(Job::Claim(true)).expect("sent");
    sender.send(Job::Claim(false)).expect("sent");
    assert_eq!(jobs.next(None), CLAIM);
    assert_eq!(jobs.next(Some(Duration::ZERO)), RELEASE);
    assert_eq!(jobs.next(Some(Duration::ZERO)), Next::Due);
    drop(sender);
    assert_eq!(jobs.next(None), Next::End);
}
