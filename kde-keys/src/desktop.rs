//! What the program needs of the desktop, as traits: the tests put mocks in
//! their place.

use asus_ux8406_kde_common::brightness::Panel;
use asus_ux8406_kde_common::geometry::{Monitor, State};
use asus_ux8406_kde_common::output::Session;
use zbus::blocking::Connection;

use crate::input::{self, Device};

/// The outputs of KWin. A configuration is answered later, by its number.
pub trait Kwin {
    /// The outputs as plain data.
    fn state(&self) -> State;

    /// The brightness of an output; none if there is no such output.
    fn panel(&self, connector: &str) -> Option<Panel>;

    /// Give KWin a layout.
    fn apply(&mut self, layout: &[Monitor]) -> u64;

    /// Set the brightness of an output; none where KWin cannot.
    fn set_brightness(&mut self, connector: &str, level: u32) -> Option<u64>;
}

impl Kwin for Session {
    fn state(&self) -> State {
        self.outputs.state()
    }

    fn panel(&self, connector: &str) -> Option<Panel> {
        self.outputs.panel(connector)
    }

    fn apply(&mut self, layout: &[Monitor]) -> u64 {
        Self::apply(self, layout)
    }

    fn set_brightness(&mut self, connector: &str, level: u32) -> Option<u64> {
        Self::set_brightness(self, connector, level)
    }
}

/// The input devices of KWin.
pub trait Devices {
    /// Refer to [`input::devices`].
    ///
    /// # Errors
    ///
    /// KWin does not list its devices.
    fn list(&self) -> zbus::Result<Vec<Device>>;

    /// Refer to [`input::set_output`].
    ///
    /// # Errors
    ///
    /// KWin did not take it.
    fn set_output(&self, sys_name: &str, connector: &str) -> zbus::Result<()>;
}

impl Devices for Connection {
    fn list(&self) -> zbus::Result<Vec<Device>> {
        input::devices(self)
    }

    fn set_output(&self, sys_name: &str, connector: &str) -> zbus::Result<()> {
        input::set_output(self, sys_name, connector)
    }
}
