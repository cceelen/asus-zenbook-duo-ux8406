//! What the program needs of the desktop, as traits: the tests put mocks in
//! their place.

use std::path::PathBuf;
use std::time::Instant;

use asus_ux8406_kde_common::geometry::{Monitor, State};
use asus_ux8406_kde_common::output::{Policy, Session};
use zbus::blocking::Connection;

use crate::config::{self, Config};
use crate::sensor::{Change, Worker};
use crate::service::{self, Status};

/// The outputs of KWin. A configuration is answered later, by its number.
pub trait Kwin {
    /// The outputs as plain data.
    fn state(&self) -> State;

    /// The auto-rotate policies of the built-in screens.
    fn policies(&self) -> Vec<(String, Policy)>;

    /// Give KWin a layout.
    fn apply(&mut self, layout: &[Monitor]) -> u64;

    /// Set auto-rotate policies; none where KWin has nothing to set.
    fn set_policies(&mut self, policies: &[(String, Policy)]) -> Option<u64>;
}

impl Kwin for Session {
    fn state(&self) -> State {
        self.outputs.state()
    }

    fn policies(&self) -> Vec<(String, Policy)> {
        self.outputs.policies()
    }

    fn apply(&mut self, layout: &[Monitor]) -> u64 {
        Self::apply(self, layout)
    }

    fn set_policies(&mut self, policies: &[(String, Policy)]) -> Option<u64> {
        Self::set_policies(self, policies)
    }
}

/// The clock, the applet, the configuration file and the sensor.
pub trait Desktop {
    /// The time now.
    fn now(&self) -> Instant;

    /// Show a status in the applet.
    fn publish(&self, status: Status);

    /// Keep the configuration.
    ///
    /// # Errors
    ///
    /// The file cannot be written.
    fn save(&self, config: &Config) -> Result<(), config::Error>;

    /// Look at the sensor service; a report comes.
    fn refresh(&self, change: Change);

    /// Claim the accelerometer, or give the claim back; a report comes.
    fn claim(&self, claim: bool);
}

/// The desktop of the session. Without a system bus there is no sensor.
pub struct Plasma {
    /// The connection of the service.
    pub bus: Connection,
    /// The worker for the sensor service.
    pub sensor: Option<Worker>,
    /// The configuration file.
    pub path: PathBuf,
}

impl Desktop for Plasma {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn publish(&self, status: Status) {
        service::publish(&self.bus, status);
    }

    fn save(&self, config: &Config) -> Result<(), config::Error> {
        config::save(&self.path, config)
    }

    fn refresh(&self, change: Change) {
        self.sensor.iter().for_each(|sensor| sensor.refresh(change));
    }

    fn claim(&self, claim: bool) {
        self.sensor.iter().for_each(|sensor| sensor.claim(claim));
    }
}
