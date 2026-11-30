//! What the program does, with mocks of KWin, of the desktop and of the
//! sensor service: each step has a mock of KWin of its own, which takes the
//! calls it expects and no other.

mod config;
mod follow;
mod hold;
mod policy;
mod restore;
mod switch;
mod turn;
mod worker;

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use asus_ux8406_kde_common::geometry::{Monitor, Size, State};
use asus_ux8406_kde_common::output::{Event, Policy};
use asus_ux8406_kde_common::rotation::Orientation;
use asus_ux8406_kde_fakes::journal;
use asus_ux8406_kde_rotation::config::{Config, Error};
use asus_ux8406_kde_rotation::desktop::{Desktop, Kwin};
use asus_ux8406_kde_rotation::rotation::{Rotation, SETTLE};
use asus_ux8406_kde_rotation::sensor::{Change, Report, Snapshot};
use asus_ux8406_kde_rotation::service::{Command, Status};

const UPPER: &str = "eDP-1";
const LOWER: &str = "eDP-2";

/// The place and the transform of a monitor.
type Place = (&'static str, i32, i32, u32);

const UPRIGHT: [Place; 2] = [(UPPER, 0, 0, 0), (LOWER, 0, 1440, 0)];
const LEFT_UP: [Place; 2] = [(UPPER, 1440, 0, 1), (LOWER, 0, 0, 1)];
const RIGHT_UP: [Place; 2] = [(UPPER, 0, 0, 3), (LOWER, 1440, 0, 3)];
const BOTTOM_UP: [Place; 2] = [(UPPER, 0, 1440, 2), (LOWER, 0, 0, 2)];
/// The lower screen alone is upside down.
const LOWER_TURNED: [Place; 2] = [(UPPER, 0, 0, 0), (LOWER, 0, 1440, 2)];

mockall::mock! {
    Kwin {}

    impl Kwin for Kwin {
        fn state(&self) -> State;
        fn policies(&self) -> Vec<(String, Policy)>;
        fn apply(&mut self, layout: &[Monitor]) -> u64;
        fn set_policies(&mut self, policies: &[(String, Policy)]) -> Option<u64>;
    }
}

mockall::mock! {
    Desktop {}

    impl Desktop for Desktop {
        fn now(&self) -> Instant;
        fn publish(&self, status: Status);
        fn save(&self, config: &Config) -> Result<(), Error>;
        fn refresh(&self, change: Change);
        fn claim(&self, claim: bool);
    }
}

fn state(places: &[Place]) -> State {
    let size = Size {
        width: 2880,
        height: 1800,
    };
    let names = places.iter().map(|place| place.0.to_owned());

    State {
        logical_mode: true,
        connected: names
            .clone()
            .map(|name| (name, Some(size)))
            .collect::<BTreeMap<_, _>>(),
        builtin: names.filter(|name| name.starts_with("eDP")).collect(),
        logical: places
            .iter()
            .map(|&(connector, x, y, transform)| Monitor {
                x,
                y,
                scale: 1.25,
                transform,
                primary: connector == LOWER,
                connectors: vec![connector.to_owned()],
            })
            .collect(),
    }
}

/// KWin with this layout. It takes no request.
fn showing(places: &[Place]) -> MockKwin {
    let mut kwin = MockKwin::new();
    let state = state(places);

    kwin.expect_state().return_const(state);
    kwin.expect_policies().return_const(Vec::new());
    kwin
}

/// KWin with a layout, which takes another one, one time.
fn taking(places: &[Place], layout: &[Place], number: u64) -> MockKwin {
    let mut kwin = showing(places);
    let wanted = state(layout).logical;

    kwin.expect_apply()
        .withf(move |layout| layout == wanted)
        .once()
        .return_const(number);
    kwin
}

fn changed() -> Vec<Event> {
    vec![Event::Changed]
}

fn refused(number: u64) -> Vec<Event> {
    vec![Event::Failed(number, "no".to_owned())]
}

fn report(change: Change, present: bool, orientation: Orientation) -> Command {
    Command::Sensor(Report::State {
        change,
        snapshot: Snapshot {
            present,
            orientation,
        },
    })
}

fn turn_lower() -> Command {
    Command::TurnScreen(LOWER.to_owned(), Orientation::BottomUp)
}

/// What the desktop got.
struct Seen {
    now: Cell<Instant>,
    claims: RefCell<Vec<bool>>,
    refreshed: RefCell<Vec<Change>>,
    saved: RefCell<Vec<Config>>,
    status: RefCell<Option<Status>>,
}

struct Program {
    rotation: Rotation<MockDesktop>,
    seen: Rc<Seen>,
}

fn desktop(seen: &Rc<Seen>) -> MockDesktop {
    let mut desktop = MockDesktop::new();

    let to = Rc::clone(seen);
    desktop.expect_now().returning_st(move || to.now.get());
    let to = Rc::clone(seen);
    desktop.expect_publish().returning_st(move |status| {
        to.status.replace(Some(status));
    });
    let to = Rc::clone(seen);
    desktop.expect_save().returning_st(move |config| {
        to.saved.borrow_mut().push(config.clone());
        Ok(())
    });
    let to = Rc::clone(seen);
    desktop
        .expect_refresh()
        .returning_st(move |change| to.refreshed.borrow_mut().push(change));
    let to = Rc::clone(seen);
    desktop
        .expect_claim()
        .returning_st(move |claim| to.claims.borrow_mut().push(claim));
    desktop
}

impl Program {
    fn start(mut kwin: MockKwin, config: Config) -> Self {
        let seen = Rc::new(Seen {
            now: Cell::new(Instant::now()),
            claims: RefCell::default(),
            refreshed: RefCell::default(),
            saved: RefCell::default(),
            status: RefCell::default(),
        });

        journal::start();

        let rotation = Rotation::new(
            &mut kwin,
            desktop(&seen),
            config,
            Arc::new(AtomicBool::new(false)),
        );

        Self { rotation, seen }
    }

    /// Without a sensor.
    fn new(places: &[Place]) -> Self {
        Self::start(showing(places), Config::default())
    }

    /// With a sensor that the program has a claim on. The laptop is upright,
    /// and the screens had the time to follow.
    fn claimed(places: &[Place]) -> Self {
        Self::held(places, Orientation::Normal)
    }

    /// The same, with the laptop in this orientation.
    fn held(places: &[Place], orientation: Orientation) -> Self {
        let mut program = Self::new(places);

        program.sensor(places, orientation);
        program.command(showing(places), Command::Sensor(Report::Claimed(true)));
        program.settle(showing(places));
        program
    }

    fn sensor(&mut self, places: &[Place], orientation: Orientation) {
        self.command(showing(places), report(Change::Property, true, orientation));
    }

    fn command(&mut self, mut kwin: MockKwin, command: Command) {
        self.rotation.on_command(&mut kwin, command);
    }

    fn outputs(&mut self, mut kwin: MockKwin, events: Vec<Event>) {
        self.rotation.on_outputs(&mut kwin, events);
    }

    fn tick(&mut self, mut kwin: MockKwin) -> Option<Instant> {
        self.rotation.on_tick(&mut kwin)
    }

    fn pass(&self, time: Duration) {
        self.seen.now.set(self.seen.now.get() + time);
    }

    /// The time to settle passes.
    fn settle(&mut self, kwin: MockKwin) {
        self.pass(SETTLE);
        assert_eq!(self.tick(kwin), None);
    }

    fn status(&self) -> Status {
        let shown = self.seen.status.borrow().clone().expect("a status");

        assert_eq!(shown, self.rotation.status());
        shown
    }

    fn enabled(&self) -> bool {
        self.status().enabled
    }

    /// The claims and releases since the last call.
    fn claims(&self) -> Vec<bool> {
        self.seen.claims.take()
    }

    /// The configurations kept since the last call.
    fn saved(&self) -> Vec<Config> {
        self.seen.saved.take()
    }
}
