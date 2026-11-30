//! What the program does, with mocks of KWin and of its input devices: each
//! step has a mock of its own, which takes the calls it expects and no other.

mod brightness;
mod lower_screen;
mod touch;

use std::collections::BTreeMap;

use asus_ux8406_kde_common::brightness::Panel;
use asus_ux8406_kde_common::geometry::{Monitor, Size, State};
use asus_ux8406_kde_common::touch::Controller;
use asus_ux8406_kde_fakes::journal;
use asus_ux8406_kde_keys::desktop::{Devices, Kwin};
use asus_ux8406_kde_keys::input::Device;
use asus_ux8406_kde_keys::keys::Keys;

const UPPER: &str = "eDP-1";
const LOWER: &str = "eDP-2";

mockall::mock! {
    Kwin {}

    impl Kwin for Kwin {
        fn state(&self) -> State;
        fn panel(&self, connector: &str) -> Option<Panel>;
        fn apply(&mut self, layout: &[Monitor]) -> u64;
        fn set_brightness(&mut self, connector: &str, level: u32) -> Option<u64>;
    }
}

mockall::mock! {
    Devices {}

    impl Devices for Devices {
        fn list(&self) -> zbus::Result<Vec<Device>>;
        fn set_output(&self, sys_name: &str, connector: &str) -> zbus::Result<()>;
    }
}

fn monitor(connector: &str, y: i32) -> Monitor {
    Monitor {
        x: 0,
        y,
        scale: 1.25,
        transform: 0,
        primary: connector == UPPER,
        connectors: vec![connector.to_owned()],
    }
}

/// Outputs that are connected, with the layout of those that are on.
fn state(connected: &[&str], logical: Vec<Monitor>) -> State {
    let size = Size {
        width: 2880,
        height: 1800,
    };

    State {
        logical_mode: true,
        connected: connected
            .iter()
            .map(|name| ((*name).to_owned(), Some(size)))
            .collect::<BTreeMap<_, _>>(),
        builtin: connected.iter().map(|name| (*name).to_owned()).collect(),
        logical,
    }
}

fn both() -> Vec<Monitor> {
    vec![monitor(UPPER, 0), monitor(LOWER, 1440)]
}

fn controllers() -> Vec<Controller> {
    [("ELAN9008", "04f3:4447"), ("ELAN9009", "04f3:4448")]
        .map(|(controller, id)| Controller {
            controller: controller.to_owned(),
            id: id.to_owned(),
        })
        .into()
}

/// The program without input devices.
fn keys() -> Keys<MockDevices> {
    let mut devices = MockDevices::new();

    journal::start();
    devices.expect_list().returning(|| Ok(Vec::new()));
    Keys::new(devices, Vec::new())
}
