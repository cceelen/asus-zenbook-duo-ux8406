//! What the program does with the key and with the outputs.

use std::time::Instant;

use asus_ux8406_kde_common::brightness::follow;
use asus_ux8406_kde_common::daemon::Handler;
use asus_ux8406_kde_common::geometry::{Monitor, State};
use asus_ux8406_kde_common::layout::{Toggle, toggle};
use asus_ux8406_kde_common::output::{Event, Session};
use asus_ux8406_kde_common::touch::{Controller, assignments};
use log::{info, warn};

use crate::desktop::{Devices, Kwin};
use crate::input;
use crate::service::Command;

/// The connector of the upper panel.
pub const UPPER: &str = "eDP-1";
/// The connector of the lower panel.
pub const LOWER: &str = "eDP-2";

/// The state of the program.
pub struct Keys<D> {
    devices: D,
    controllers: Vec<Controller>,
    /// The layout from before the key switched the lower screen off.
    saved: Option<Vec<Monitor>>,
    /// The configurations that KWin has not answered yet, each with the
    /// layout to remember once KWin took it.
    pending: Vec<(u64, Option<Vec<Monitor>>)>,
    /// The configuration that sets the brightness of the lower panel, as
    /// long as KWin has not answered it.
    brightness: Option<u64>,
}

impl<D: Devices> Keys<D> {
    /// The program with the input devices and the touch controllers of the
    /// machine.
    #[must_use]
    pub const fn new(devices: D, controllers: Vec<Controller>) -> Self {
        Self {
            devices,
            controllers,
            saved: None,
            pending: Vec::new(),
            brightness: None,
        }
    }

    /// Give each touchscreen and pen its panel, where it acts on no output.
    pub fn assign(&self, state: &State) {
        let assignments = assignments(&self.controllers, state, UPPER, LOWER);

        match self.devices.list() {
            Ok(devices) => {
                for (sys_name, connector) in input::plan(&devices, &assignments) {
                    match self.devices.set_output(&sys_name, &connector) {
                        Ok(()) => info!("input device {sys_name}: on {connector}"),
                        Err(error) => warn!("input device {sys_name}: {error}"),
                    }
                }
            }
            Err(error) => warn!("KWin's input devices: {error}"),
        }
    }

    fn toggle(&mut self, kwin: &mut impl Kwin) {
        let Toggle { apply, save } = toggle(&kwin.state(), self.saved.as_deref(), LOWER, UPPER);

        if let Some(layout) = apply {
            let number = kwin.apply(&layout);

            self.pending.push((number, save));
        } else {
            info!("the lower screen is not connected or not by itself: nothing to do");
            self.saved = save;
        }
    }

    /// Give the lower panel the brightness of the upper panel, where they
    /// differ and KWin has not got a change of it already.
    pub fn follow_brightness(&mut self, kwin: &mut impl Kwin) {
        let level = follow(kwin.panel(UPPER), kwin.panel(LOWER));

        if let (Some(level), None) = (level, self.brightness) {
            self.brightness = kwin
                .set_brightness(LOWER, level)
                .inspect(|_| info!("{LOWER}: brightness {level}, as {UPPER}"));
        }
    }

    /// Whether this answer was that to the brightness configuration, and KWin
    /// took it.
    fn answered(&mut self, number: u64, refusal: Option<&str>) -> bool {
        if self.brightness == Some(number) {
            self.brightness = None;
            if let Some(reason) = refusal {
                warn!("KWin did not take the brightness: {reason}");
                return false;
            }
            return true;
        }
        let (answered, pending) = std::mem::take(&mut self.pending)
            .into_iter()
            .partition::<Vec<_>, _>(|(pending, _)| *pending == number);

        self.pending = pending;
        for (_, save) in answered {
            match refusal {
                None => self.saved = save,
                Some(reason) => warn!("KWin did not take the layout: {reason}"),
            }
        }
        false
    }

    /// The outputs changed, or KWin answered a configuration.
    pub fn on_outputs(&mut self, kwin: &mut impl Kwin, events: Vec<Event>) {
        let mut look = false;

        for event in events {
            look |= match event {
                Event::Changed => {
                    self.assign(&kwin.state());
                    true
                }
                Event::Applied(number) => self.answered(number, None),
                Event::Failed(number, reason) => self.answered(number, Some(&reason)),
            };
        }
        if look {
            self.follow_brightness(kwin);
        }
    }

    /// A command came.
    pub fn on_command(&mut self, kwin: &mut impl Kwin, command: Command) {
        match command {
            Command::Toggle => self.toggle(kwin),
            Command::Devices => self.assign(&kwin.state()),
        }
    }
}

impl<D: Devices> Handler for Keys<D> {
    type Command = Command;

    fn outputs(&mut self, session: &mut Session, events: Vec<Event>) {
        self.on_outputs(session, events);
    }

    fn command(&mut self, session: &mut Session, command: Command) {
        self.on_command(session, command);
    }

    fn tick(&mut self, _: &mut Session) -> Option<Instant> {
        None
    }

    fn done(&self) -> bool {
        false
    }
}
