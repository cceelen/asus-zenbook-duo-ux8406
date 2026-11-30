//! The program that turns the built-in screens with the laptop in KDE
//! Plasma, as the GNOME extension `builtin-screen-rotation` does in GNOME:
//! both screens turned and side by side, in the order in which they lie,
//! and the layout from before upright again. Nothing in it is specific to
//! one model.
//!
//! It is a client of KWin's output management on Wayland (refer to
//! [`asus_ux8406_kde_common::output`]) and of iio-sensor-proxy on the system
//! bus ([`sensor`]), and it offers [`service::NAME`] on the session bus for
//! its applet in the system tray.

pub mod cli;
pub mod config;
pub mod desktop;
pub mod restore;
pub mod rotation;
pub mod sensor;
pub mod service;
pub mod shortcut;

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use asus_ux8406_kde_common::output::{Policy, Session};
use asus_ux8406_kde_common::{daemon, output};
use log::{info, warn};

pub use cli::{Action, Cli};
use desktop::Plasma;
use rotation::Rotation;
use sensor::{Backoff, Sensor, Worker, to_program};
use service::Command;
use zbus::blocking::connection::Builder;

/// Why the program stopped.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The outputs cannot be followed.
    #[error(transparent)]
    Outputs(#[from] output::Error),
    /// The session bus failed, or the service runs already.
    #[error("session bus: {0}")]
    Bus(#[from] zbus::Error),
    /// The configuration file cannot be read or written.
    #[error(transparent)]
    Config(#[from] config::Error),
    /// The event loop failed.
    #[error(transparent)]
    Loop(#[from] daemon::Error),
    /// KWin did not take the policies back.
    #[error("KWin did not take the policies: {0}")]
    Refused(String),
}

/// Do what the command line asks.
///
/// # Errors
///
/// Refer to [`Error`].
pub fn execute(cli: &Cli) -> Result<(), Error> {
    match cli.action.unwrap_or(Action::Run) {
        Action::Run => run(),
        Action::Restore => restore(),
    }
}

/// The worker for the sensor service, whose reports go to the program as
/// commands. None without a system bus.
fn sensor(sender: &calloop::channel::Sender<Command>) -> Option<Worker> {
    Sensor::connect()
        .and_then(|sensor| Worker::spawn(sensor, Backoff::DEFAULT, to_program(sender.clone())))
        .map(|(worker, _)| worker)
        .inspect_err(|error| warn!("no orientation sensor: system bus: {error}"))
        .ok()
}

/// Follow the orientation of the laptop until the session ends.
///
/// # Errors
///
/// Refer to [`Error`].
pub fn run() -> Result<(), Error> {
    let path = config::path()?;
    let config = config::load(&path)?;
    let mut session = Session::connect()?;
    let (sender, commands) = calloop::channel::channel();
    let sensor = sensor(&sender);
    let status = service::Status {
        enabled: config.enabled,
        screens: Vec::new(),
        control: asus_ux8406_kde_common::rotation::Control::None,
        clockwise: false,
        counterclockwise: false,
    };
    let stopping = Arc::new(AtomicBool::new(false));
    let pressed = sender.clone();
    let bus = service::serve(Builder::session(), sender, status, Arc::clone(&stopping))?;

    // Without the signals of kglobalacceld, the program works without the
    // shortcut, and says so. A kglobalacceld that is not there yet is no
    // error: the program registers when it comes.
    if let Err(error) = shortcut::follow(&bus, pressed) {
        warn!("no global shortcut: {error}");
    }
    let rotation = Rotation::new(&mut session, Plasma { bus, sensor, path }, config, stopping);

    daemon::run(session, rotation, commands)?;
    Ok(())
}

/// Stop the program of this session, and give each built-in screen the
/// auto-rotate policy of KWin from before the program set it to `never`.
///
/// # Errors
///
/// Refer to [`Error`].
pub fn restore() -> Result<(), Error> {
    let path = config::path()?;

    restore::quit_running();

    let mut config = config::load(&path)?;
    let mut session = Session::connect()?;
    let connected = session.outputs.state().connected;
    let policies: Vec<(String, Policy)> = config
        .policies
        .iter()
        .filter(|(connector, _)| connected.contains_key(*connector))
        .filter_map(|(connector, policy)| {
            Policy::parse(policy).map(|policy| (connector.clone(), policy))
        })
        .collect();

    if let Some(number) = session.set_policies(&policies) {
        session
            .flush()
            .and_then(|()| session.wait(number))?
            .map_err(Error::Refused)?;
    }
    for (connector, policy) in &policies {
        info!(
            "{connector}: KWin's auto-rotate is {} again",
            policy.as_str()
        );
        config.policies.remove(connector);
    }
    config::save(&path, &config)?;
    Ok(())
}
